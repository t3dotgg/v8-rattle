// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/baseline-compiler.cc, src/baseline/baseline-compiler.h

use std::marker::PhantomData;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::KB;
use crate::lib::bit::bit_ceil;
use crate::lib::functional::{ConstructGetKeywordValuesFromLocaleClosure, __policy_func, __policy_storage, function_5};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, default_delete, make_unique_with_n, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::utility::pair;
use crate::lib::variant::variant_3;
use crate::lib::vector::vector;
use crate::opaque::MarkAsIndirectJumpTargetTag;
use crate::src::base::bit_field::BitField;
use crate::src::base::logging::{cmp_eq_impl_5, unreachable, v8_fatal};
use crate::src::base::numerics::checked_math::{CheckedNumeric, mul};
use crate::src::base::numerics::clamped_math::clamp_mul;
use crate::src::base::numerics::safe_conversions_impl::IntegerRepresentation;
use crate::src::base::strong_alias::{CodeObjectRequired, StrongAlias};
use crate::src::base::vlq::vlq_encode_unsigned_u8;
use crate::src::baseline::baseline_assembler::{BaselineAssembler, CompressionMode};
use crate::src::baseline::x64::baseline_assembler_x64::{
    Push, PushHelper, PushHelperRegisterList, PushReverse, PushSingle, ScratchRegisterScope,
};
use crate::src::baseline::x64::baseline_compiler_x64::FALLBACK_BUILTIN_CALL_JUMP_MODE_FOR_BASELINE;
use crate::src::builtins::builtins_constructor::ConstructorBuiltins;
use crate::src::codegen::assembler::{
    AssemblerBase, AssemblerBuffer, AssemblerOptions, BuiltinCallJumpMode, new_assembler_buffer,
};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::interface_descriptors::{
    AsyncFunctionAwaitDescriptor, AsyncFunctionEnterDescriptor, AsyncFunctionRejectDescriptor,
    AsyncFunctionResolveDescriptor, AsyncGeneratorAwaitDescriptor, AsyncGeneratorRejectDescriptor,
    AsyncGeneratorResolveDescriptor, AsyncGeneratorYieldWithAwaitDescriptor, BaselineLeaveFrameDescriptor,
    BaselineOutOfLinePrologueDescriptor, BinaryOpBaselineDescriptor, BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
    CallInterfaceDescriptor, CallTrampolineBaselineCompactDescriptor, CallTrampolineBaselineDescriptor,
    CallTrampolineDescriptor, CallWithSpreadBaselineDescriptor, CloneObjectBaselineDescriptor,
    CompareBaselineDescriptor, CompareBaselineDescriptorParameterIndices, CompareWithEmbeddedFeedbackOffsetDescriptor,
    ConstructBaselineDescriptor, ConstructForwardAllArgsBaselineDescriptor,
    ConstructForwardAllArgsBaselineDescriptorParameterIndices, ConstructWithSpreadBaselineDescriptor,
    ConstructWithSpreadBaselineDescriptorParameterIndices, CopyDataPropertiesDescriptor,
    CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor, CreateArrayFromSlowBoilerplateDescriptor,
    CreateGeneratorObjectDescriptor, CreateIterResultObjectDescriptor, CreateObjectFromSlowBoilerplateDescriptor,
    DefineKeyedOwnBaselineDescriptor, DeletePropertyDescriptor, EnumeratedKeyedLoadBaselineDescriptor,
    FindNonDefaultConstructorOrConstructDescriptor, FirstInvalidRegisterHelper, FirstInvalidRegisterHelper_2,
    ForInEnumerateDescriptor, ForInPrepareDescriptor, GetParameterCount, IterableToListWithSymbolLookupDescriptor,
    KeyedHasICBaselineDescriptor, KeyedLoadBaselineDescriptor, LoadBaselineDescriptor, LoadGlobalBaselineDescriptor,
    LoadWithReceiverAndVectorDescriptor, LoadWithReceiverBaselineDescriptor, LookupBaselineDescriptor, NO_CONTEXT,
    OnStackReplacementDescriptor, ResumeGeneratorBaselineDescriptor, STACK_ARGUMENT_ORDER, StackArgumentOrder,
    StaticCallInterfaceDescriptor, StoreBaselineDescriptor, StoreGlobalBaselineDescriptor,
    SuspendGeneratorBaselineDescriptor, TypeConversionBaselineDescriptor, UnaryOpBaselineDescriptor,
    UnaryOpWithEmbeddedFeedbackOffsetDescriptor, WriteBarrierDescriptor,
};
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::x64::register_x64;
use crate::src::codegen::x64::assembler_x64::{Condition, Operand};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{
    CONTEXT_REGISTER, INTERPRETER_ACCUMULATOR_REGISTER, JAVA_SCRIPT_CALL_TARGET_REGISTER, RETURN_REGISTER0,
    RETURN_REGISTER1,
};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AddStringConstantAndInternalizeVariant, AllocationType, BinaryOperationFeedback, BinaryOperationFeedbackType,
    BinaryOperationFeedbackTypeIndex, CompareOperationFeedback, CompareOperationFeedbackType,
    CompareOperationFeedbackTypeIndex, EMBEDDED_FEEDBACK_OPERAND_INDEX, LanguageMode,
    UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX, js_parameter_count,
};
use crate::src::common::operation::Operation;
use crate::src::copies::base::macros::round_up_value_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::gen_::intl_wasm::interface_descriptors::{
    ArrayDestructureDescriptor, CreateAsyncFromSyncIteratorBaselineDescriptor, CreateEmptyArrayLiteralDescriptor,
    CreateEmptyLiteralObjectDescriptor, CreateRegExpLiteralDescriptor, CreateShallowArrayLiteralDescriptor,
    CreateShallowObjectLiteralDescriptor, FastNewClosureBaselineDescriptor,
    FastNewClosureBaselineDescriptorParameterIndices, FastNewFunctionContextEvalDescriptor,
    FastNewFunctionContextFunctionDescriptor, FastNewFunctionContextFunctionWithCellsDescriptor,
    FastNewRestArgumentsDescriptor, FastNewSloppyArgumentsDescriptor, FastNewStrictArgumentsDescriptor,
    ForInNextDescriptor, ForOfNextBaselineDescriptor, GetImportMetaObjectBaselineDescriptor,
    GetIteratorBaselineDescriptor, GetTemplateObjectDescriptor, IncBlockCounterDescriptor,
    LoadFromContextCellDescriptor, StoreContextElementBaselineDescriptor, StoreCurrentContextElementBaselineDescriptor,
    ToBooleanDescriptor, ToBooleanForBaselineJumpDescriptor, ToNameDescriptor, ToObjectDescriptor, ToStringDescriptor,
};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::CodeBuilder;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_generator::{JSGeneratorObject, ResumeMode};
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedSmi, TaggedTaggedIndex};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::memcopy::mem_copy;
use crate::src::zone::zone::Zone;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::codegen::register::are_aliased};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOffsetTableBuilder {
    pub previous_pc: usize,
    pub bytes: vector<u8, allocator<u8>>,
}

impl BytecodeOffsetTableBuilder {
    #[inline]
    pub unsafe fn new() -> Self { Self { previous_pc: 0, bytes: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.bytes.destroy(); }

    #[inline]
    pub unsafe fn add_position(&self, pc_offset: usize) {
        let pc_diff = pc_offset.wrapping_sub(self.previous_pc);
        rt::dcheck!(pc_diff >= 0);
        rt::dcheck!(pc_diff <= u32::MAX as usize);
        vlq_encode_unsigned_u8(self.bytes.p(), pc_diff as u32);
        self.m().previous_pc = pc_offset;
    }

    #[inline]
    pub unsafe fn reserve(&self, size: usize) { self.bytes.reserve(size); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler {
    pub local_isolate: Ptr<LocalIsolate>,
    pub stats: Ptr<RuntimeCallStats>,
    pub shared_function_info: Handle_2<SharedFunctionInfo>,
    pub interpreter_data: Handle_2<HeapObject>,
    pub bytecode: Handle_2<BytecodeArray>,
    pub zone: Zone,
    pub masm: MacroAssembler,
    pub basm: BaselineAssembler,
    pub iterator: BytecodeArrayIterator,
    pub bytecode_offset_table_builder: BytecodeOffsetTableBuilder,
    pub allow_sparkplug_plus: bool,
    pub labels: Ptr<Label>,
    pub label_tags: BitVector,
}

impl BaselineCompiler {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.bytecode_offset_table_builder.destroy();
        self.iterator.destroy();
        self.masm.destroy();
        self.zone.destroy();
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BaselineCompilerStackCheckBehavior {
    EnableStackCheck,
    DisableStackCheck,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareBranchCandidate {
    pub true_offset: i32,
    pub false_offset: i32,
}

impl BaselineCompiler {
    #[inline]
    pub unsafe fn iterator(&self) -> Ptr<BytecodeArrayIterator> { self.iterator.p() }

    #[inline]
    pub unsafe fn ensure_label(&self, offset: i32, mark: StrongAlias<MarkAsIndirectJumpTargetTag, bool>) -> Ptr<Label> {
        let label = self.labels.offset(offset as isize);
        if !self.label_tags.contains(offset.wrapping_mul(2)) {
            self.label_tags.add(offset.wrapping_mul(2));
            rt::new_at(label, Label::new());
        }
        if *mark.to_ref() {
            self.mark_indirect_jump_target(offset);
        }
        label
    }

    #[inline]
    pub unsafe fn is_jump_target(&self, offset: i32) -> bool { self.label_tags.contains(offset.wrapping_mul(2)) }

    #[inline]
    pub unsafe fn is_indirect_jump_target(&self, offset: i32) -> bool {
        self.label_tags.contains(offset.wrapping_mul(2).wrapping_add(1))
    }

    #[inline]
    pub unsafe fn mark_indirect_jump_target(&self, offset: i32) {
        self.label_tags.add(offset.wrapping_mul(2).wrapping_add(1));
    }
}

impl rt::Destroy for BaselineCompiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BaselineCompiler) { BaselineCompiler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveAccumulatorScope {
    pub assembler: Ptr<BaselineAssembler>,
}

impl rt::Destroy for SaveAccumulatorScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveAccumulatorScope) { SaveAccumulatorScope::destroy(&*this) }
}

impl BytecodeOffsetTableBuilder {
    pub unsafe fn to_bytecode_offset_table(&self, isolate: Ptr<LocalIsolate>) -> Handle_2<TrustedByteArray> {
        if self.bytes.empty() {
            return isolate.factory().empty_trusted_byte_array();
        }
        let bytes_size = self.bytes.size() as u32;
        let table = isolate.factory().new_trusted_byte_array(bytes_size, AllocationType::Trusted);
        mem_copy(table.begin().cast(), self.bytes.data_mut().cast(), bytes_size as usize);
        table
    }
}

pub unsafe fn check_args<Args1: Copy, Args2: Copy, Args3: Copy>(
    args: Ptr<BaselineAssembler>,
    args_2: Args1,
    args_3: Args2,
    args_4: Args3,
) {
}

pub unsafe fn check_args_4<Args1: Copy>(args: Ptr<BaselineAssembler>, args_2: Args1) {}

pub unsafe fn check_args_baseline_assembler_2<Args1: Copy, Args2: Copy>(
    args: Ptr<BaselineAssembler>,
    args_2: Args1,
    args_3: Args2,
) {
}

pub unsafe fn check_args_3<Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy, Args6: Copy>(
    args: Ptr<BaselineAssembler>,
    args_2: Args1,
    args_3: Args2,
    args_4: Args3,
    args_5: Args4,
    args_6: Args5,
    args_7: Args6,
) {
}

pub unsafe fn check_args_baseline_assembler<Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy>(
    args: Ptr<BaselineAssembler>,
    args_2: Args1,
    args_3: Args2,
    args_4: Args3,
    args_5: Args4,
) {
}

pub unsafe fn check_args_register<Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy>(
    args: Ptr<BaselineAssembler>,
    args_2: Register,
    args_3: Args2,
    args_4: Args3,
    args_5: Args4,
    args_6: Args5,
) {
}

pub unsafe fn check_args_u32(
    args: Ptr<BaselineAssembler>,
    args_2: Register,
    args_3: register_x64::Register,
    args_4: u32,
    args_5: Register,
    args_6: TaggedTaggedIndex,
    args_7: RootIndex,
    args_8: RegisterList,
) {
}

pub unsafe fn check_args_2(args: Ptr<BaselineAssembler>) {}

pub unsafe fn check_setting_doesnt_clobber(target: register_x64::Register) {}

pub unsafe fn check_setting_doesnt_clobber_with_3_args<Args0: Copy, Args1: Copy, Args2: Copy>(
    target: register_x64::Register,
    args: Args0,
    args_2: Args1,
    args_3: Args2,
) {
}

pub unsafe fn check_setting_doesnt_clobber_with_2_args<Args0: Copy, Args1: Copy>(
    target: register_x64::Register,
    args: Args0,
    args_2: Args1,
) {
}

pub unsafe fn check_setting_doesnt_clobber_with_arg<Args0: Copy>(target: register_x64::Register, args: Args0) {}

pub unsafe fn check_setting_doesnt_clobber_with_5_args<
    Args0: Copy,
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    Args4: Copy,
>(
    target: register_x64::Register,
    args: Args0,
    args_2: Args1,
    args_3: Args2,
    args_4: Args3,
    args_5: Args4,
) {
}

pub unsafe fn check_setting_doesnt_clobber_with_4_args<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy>(
    target: register_x64::Register,
    args: Args0,
    args_2: Args1,
    args_3: Args2,
    args_4: Args3,
) {
}

pub unsafe fn check_setting_doesnt_clobber_u32(
    target: register_x64::Register,
    args: register_x64::Register,
    args_2: u32,
    args_3: Register,
    args_4: TaggedTaggedIndex,
    args_5: RootIndex,
    args_6: RegisterList,
) {
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper<Descriptor, const ARG_INDEX: i32, Args0, Args1, Args2> {
    pub _empty: u8,
    pub _of: PhantomData<(Descriptor, Args0, Args1, Args2)>,
}

pub type ArgumentSettingHelperArrayDestructureDescriptor =
    ArgumentSettingHelper<ArrayDestructureDescriptor, 0, register_x64::Register, i32, register_x64::Register>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelperIsRegister_2<Descriptor, const ARG_INDEX: i32, Args0, Args1> {
    pub _empty: u8,
    pub _of: PhantomData<(Descriptor, Args0, Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_2<Descriptor, const ARG_INDEX: i32, Args0> {
    pub _empty: u8,
    pub _of: PhantomData<(Descriptor, Args0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelperIsRegister_4<Descriptor, const ARG_INDEX: i32, Args0, Args1, Args2, Args3, Args4, Args5>
{
    pub _empty: u8,
    pub _of: PhantomData<(Descriptor, Args0, Args1, Args2, Args3, Args4, Args5)>,
}

pub type ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor0 = ArgumentSettingHelperIsRegister_4<
    BaselineOutOfLinePrologueDescriptor,
    0,
    register_x64::Register,
    register_x64::Register,
    register_x64::Register,
    i32,
    register_x64::Register,
    Handle_2<BytecodeArray>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelperIsRegister_3<Descriptor, const ARG_INDEX: i32, Args0, Args1, Args2, Args3, Args4> {
    pub _empty: u8,
    pub _of: PhantomData<(Descriptor, Args0, Args1, Args2, Args3, Args4)>,
}

pub type ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor1 = ArgumentSettingHelperIsRegister_3<
    BaselineOutOfLinePrologueDescriptor,
    1,
    register_x64::Register,
    register_x64::Register,
    i32,
    register_x64::Register,
    Handle_2<BytecodeArray>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelperIsRegister<Descriptor, const ARG_INDEX: i32, Args0, Args1, Args2, Args3> {
    pub _empty: u8,
    pub _of: PhantomData<(Descriptor, Args0, Args1, Args2, Args3)>,
}

pub type ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor2 = ArgumentSettingHelperIsRegister<
    BaselineOutOfLinePrologueDescriptor,
    2,
    register_x64::Register,
    i32,
    register_x64::Register,
    Handle_2<BytecodeArray>,
>;

pub type ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor3 =
    ArgumentSettingHelper<BaselineOutOfLinePrologueDescriptor, 3, i32, register_x64::Register, Handle_2<BytecodeArray>>;

pub type ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor4 = ArgumentSettingHelperIsRegister_2<
    BaselineOutOfLinePrologueDescriptor,
    4,
    register_x64::Register,
    Handle_2<BytecodeArray>,
>;

pub type ArgumentSettingHelperBinaryOpBaselineDescriptor =
    ArgumentSettingHelper<BinaryOpBaselineDescriptor, 0, Register, register_x64::Register, u32>;

pub type ArgumentSettingHelperBinaryOpWithEmbeddedFeedbackOffsetDescriptorSmi =
    ArgumentSettingHelper<BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 0, register_x64::Register, TaggedSmi, i32>;

pub type ArgumentSettingHelperBinaryOpWithEmbeddedFeedbackOffsetDescriptorRegister =
    ArgumentSettingHelper<BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 0, Register, register_x64::Register, i32>;

pub type ArgumentSettingHelperCallTrampolineDescriptor0 =
    ArgumentSettingHelperIsRegister<CallTrampolineDescriptor, 0, register_x64::Register, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineDescriptor1 =
    ArgumentSettingHelper<CallTrampolineDescriptor, 1, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32RootIndex = ArgumentSettingHelperIsRegister_4<
    CallTrampolineBaselineDescriptor,
    0,
    Register,
    u32,
    u32,
    RootIndex,
    Register,
    Register,
>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32RootIndex_2 =
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineDescriptor, 0, Register, u32, u32, RootIndex, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32RootIndex_3 =
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineDescriptor, 0, Register, u32, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32RootIndex_4 =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 0, Register, u32, u32, RootIndex>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32Register = ArgumentSettingHelperIsRegister_4<
    CallTrampolineBaselineDescriptor,
    0,
    Register,
    u32,
    u32,
    Register,
    Register,
    Register,
>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32Register_2 =
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineDescriptor, 0, Register, u32, u32, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32Register_3 =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 0, Register, u32, u32, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32RegisterList =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 0, Register, u32, u32, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRootIndexRegister =
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineDescriptor, 1, u32, u32, RootIndex, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRootIndexRegister_2 =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 1, u32, u32, RootIndex, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRootIndexRegisterList =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 1, u32, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRootIndex =
    ArgumentSettingHelper<CallTrampolineBaselineDescriptor, 1, u32, u32, RootIndex>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterU32 =
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineDescriptor, 1, u32, u32, Register, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterU32_2 =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 1, u32, u32, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterU32_3 =
    ArgumentSettingHelper<CallTrampolineBaselineDescriptor, 1, u32, u32, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterList1 =
    ArgumentSettingHelper<CallTrampolineBaselineDescriptor, 1, u32, u32, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterRootIndex =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 2, u32, RootIndex, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterRootIndex_2 =
    ArgumentSettingHelper<CallTrampolineBaselineDescriptor, 2, u32, RootIndex, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterList2 =
    ArgumentSettingHelper<CallTrampolineBaselineDescriptor, 2, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterRegister =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 2, u32, Register, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterRegister_2 =
    ArgumentSettingHelper<CallTrampolineBaselineDescriptor, 2, u32, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorU32RootIndex = ArgumentSettingHelperIsRegister_3<
    CallTrampolineBaselineCompactDescriptor,
    0,
    Register,
    u32,
    RootIndex,
    Register,
    Register,
>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorU32RootIndex_2 =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineCompactDescriptor, 0, Register, u32, RootIndex, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorU32RootIndex_3 =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineCompactDescriptor, 0, Register, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorU32RootIndex_4 =
    ArgumentSettingHelper<CallTrampolineBaselineCompactDescriptor, 0, Register, u32, RootIndex>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorU32Register = ArgumentSettingHelperIsRegister_3<
    CallTrampolineBaselineCompactDescriptor,
    0,
    Register,
    u32,
    Register,
    Register,
    Register,
>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorU32Register_2 =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineCompactDescriptor, 0, Register, u32, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorU32Register_3 =
    ArgumentSettingHelper<CallTrampolineBaselineCompactDescriptor, 0, Register, u32, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorU32RegisterList =
    ArgumentSettingHelper<CallTrampolineBaselineCompactDescriptor, 0, Register, u32, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRootIndexRegister =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineCompactDescriptor, 1, u32, RootIndex, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRootIndexRegister_2 =
    ArgumentSettingHelper<CallTrampolineBaselineCompactDescriptor, 1, u32, RootIndex, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRootIndexRegisterList =
    ArgumentSettingHelper<CallTrampolineBaselineCompactDescriptor, 1, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRegisterRegister =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineCompactDescriptor, 1, u32, Register, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRegister =
    ArgumentSettingHelper<CallTrampolineBaselineCompactDescriptor, 1, u32, Register, Register>;

pub type ArgumentSettingHelperCallWithSpreadBaselineDescriptor0 =
    ArgumentSettingHelperIsRegister_3<CallWithSpreadBaselineDescriptor, 0, Register, u32, Register, u32, RegisterList>;

pub type ArgumentSettingHelperCallWithSpreadBaselineDescriptor1 =
    ArgumentSettingHelperIsRegister<CallWithSpreadBaselineDescriptor, 1, u32, Register, u32, RegisterList>;

pub type ArgumentSettingHelperCallWithSpreadBaselineDescriptor2 =
    ArgumentSettingHelper<CallWithSpreadBaselineDescriptor, 2, Register, u32, RegisterList>;

pub type ArgumentSettingHelperCloneObjectBaselineDescriptor =
    ArgumentSettingHelper<CloneObjectBaselineDescriptor, 0, Register, TaggedSmi, TaggedTaggedIndex>;

pub type ArgumentSettingHelperCompareBaselineDescriptor =
    ArgumentSettingHelper<CompareBaselineDescriptor, 0, Register, register_x64::Register, u32>;

pub type ArgumentSettingHelperCompareWithEmbeddedFeedbackOffsetDescriptor =
    ArgumentSettingHelper<CompareWithEmbeddedFeedbackOffsetDescriptor, 0, Register, register_x64::Register, i32>;

pub type ArgumentSettingHelperConstructForwardAllArgsBaselineDescriptor = ArgumentSettingHelper<
    ConstructForwardAllArgsBaselineDescriptor,
    0,
    Register,
    register_x64::Register,
    TaggedTaggedIndex,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelperConstructWithSpreadBaselineDescriptor0 {
    pub _empty: u8,
}

pub type ArgumentSettingHelperConstructWithSpreadBaselineDescriptor1 = ArgumentSettingHelperIsRegister_4<
    ConstructWithSpreadBaselineDescriptor,
    1,
    register_x64::Register,
    u32,
    Register,
    TaggedTaggedIndex,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelperConstructWithSpreadBaselineDescriptor2 = ArgumentSettingHelperIsRegister_3<
    ConstructWithSpreadBaselineDescriptor,
    2,
    u32,
    Register,
    TaggedTaggedIndex,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelperConstructWithSpreadBaselineDescriptor3 = ArgumentSettingHelperIsRegister<
    ConstructWithSpreadBaselineDescriptor,
    3,
    Register,
    TaggedTaggedIndex,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelperConstructWithSpreadBaselineDescriptor4 =
    ArgumentSettingHelper<ConstructWithSpreadBaselineDescriptor, 4, TaggedTaggedIndex, RootIndex, RegisterList>;

pub type ArgumentSettingHelperConstructBaselineDescriptor0 = ArgumentSettingHelperIsRegister_4<
    ConstructBaselineDescriptor,
    0,
    Register,
    register_x64::Register,
    u32,
    u32,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelperConstructBaselineDescriptor1 = ArgumentSettingHelperIsRegister_3<
    ConstructBaselineDescriptor,
    1,
    register_x64::Register,
    u32,
    u32,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelperConstructBaselineDescriptor2 =
    ArgumentSettingHelperIsRegister<ConstructBaselineDescriptor, 2, u32, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelperConstructBaselineDescriptor3 =
    ArgumentSettingHelper<ConstructBaselineDescriptor, 3, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelperCopyDataPropertiesWithExcludedPropertiesOnStackDescriptor = ArgumentSettingHelper<
    CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor,
    0,
    Register,
    i32,
    register_x64::Register,
>;

pub type ArgumentSettingHelperCreateArrayFromSlowBoilerplateDescriptor0 = ArgumentSettingHelperIsRegister<
    CreateArrayFromSlowBoilerplateDescriptor,
    0,
    Operand,
    TaggedTaggedIndex,
    Handle_2<HeapObject>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateArrayFromSlowBoilerplateDescriptor1 = ArgumentSettingHelper<
    CreateArrayFromSlowBoilerplateDescriptor,
    1,
    TaggedTaggedIndex,
    Handle_2<HeapObject>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateArrayFromSlowBoilerplateDescriptor2 =
    ArgumentSettingHelperIsRegister_2<CreateArrayFromSlowBoilerplateDescriptor, 2, Handle_2<HeapObject>, TaggedSmi>;

pub type ArgumentSettingHelperCreateObjectFromSlowBoilerplateDescriptor0 = ArgumentSettingHelperIsRegister<
    CreateObjectFromSlowBoilerplateDescriptor,
    0,
    Operand,
    TaggedTaggedIndex,
    Handle_2<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateObjectFromSlowBoilerplateDescriptor1 = ArgumentSettingHelper<
    CreateObjectFromSlowBoilerplateDescriptor,
    1,
    TaggedTaggedIndex,
    Handle_2<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateObjectFromSlowBoilerplateDescriptor2 = ArgumentSettingHelperIsRegister_2<
    CreateObjectFromSlowBoilerplateDescriptor,
    2,
    Handle_2<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateRegExpLiteralDescriptor0 = ArgumentSettingHelperIsRegister<
    CreateRegExpLiteralDescriptor,
    0,
    Operand,
    TaggedTaggedIndex,
    Handle_2<HeapObject>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateRegExpLiteralDescriptor1 =
    ArgumentSettingHelper<CreateRegExpLiteralDescriptor, 1, TaggedTaggedIndex, Handle_2<HeapObject>, TaggedSmi>;

pub type ArgumentSettingHelperCreateRegExpLiteralDescriptor2 =
    ArgumentSettingHelperIsRegister_2<CreateRegExpLiteralDescriptor, 2, Handle_2<HeapObject>, TaggedSmi>;

pub type ArgumentSettingHelperCreateShallowArrayLiteralDescriptor0 = ArgumentSettingHelperIsRegister<
    CreateShallowArrayLiteralDescriptor,
    0,
    Operand,
    TaggedTaggedIndex,
    Handle_2<HeapObject>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateShallowArrayLiteralDescriptor1 =
    ArgumentSettingHelper<CreateShallowArrayLiteralDescriptor, 1, TaggedTaggedIndex, Handle_2<HeapObject>, TaggedSmi>;

pub type ArgumentSettingHelperCreateShallowArrayLiteralDescriptor2 =
    ArgumentSettingHelperIsRegister_2<CreateShallowArrayLiteralDescriptor, 2, Handle_2<HeapObject>, TaggedSmi>;

pub type ArgumentSettingHelperCreateShallowObjectLiteralDescriptor0 = ArgumentSettingHelperIsRegister<
    CreateShallowObjectLiteralDescriptor,
    0,
    Operand,
    TaggedTaggedIndex,
    Handle_2<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateShallowObjectLiteralDescriptor1 = ArgumentSettingHelper<
    CreateShallowObjectLiteralDescriptor,
    1,
    TaggedTaggedIndex,
    Handle_2<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateShallowObjectLiteralDescriptor2 = ArgumentSettingHelperIsRegister_2<
    CreateShallowObjectLiteralDescriptor,
    2,
    Handle_2<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperDefineKeyedOwnBaselineDescriptor0 = ArgumentSettingHelperIsRegister_3<
    DefineKeyedOwnBaselineDescriptor,
    0,
    Register,
    Register,
    register_x64::Register,
    TaggedSmi,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperDefineKeyedOwnBaselineDescriptor1 = ArgumentSettingHelperIsRegister<
    DefineKeyedOwnBaselineDescriptor,
    1,
    Register,
    register_x64::Register,
    TaggedSmi,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperDefineKeyedOwnBaselineDescriptor2 =
    ArgumentSettingHelper<DefineKeyedOwnBaselineDescriptor, 2, register_x64::Register, TaggedSmi, TaggedTaggedIndex>;

pub type ArgumentSettingHelperDeletePropertyDescriptor =
    ArgumentSettingHelper<DeletePropertyDescriptor, 0, Register, register_x64::Register, TaggedSmi>;

pub type ArgumentSettingHelperEnumeratedKeyedLoadBaselineDescriptor0 = ArgumentSettingHelperIsRegister_3<
    EnumeratedKeyedLoadBaselineDescriptor,
    0,
    Register,
    register_x64::Register,
    Register,
    Register,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperEnumeratedKeyedLoadBaselineDescriptor1 = ArgumentSettingHelperIsRegister<
    EnumeratedKeyedLoadBaselineDescriptor,
    1,
    register_x64::Register,
    Register,
    Register,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperEnumeratedKeyedLoadBaselineDescriptor2 =
    ArgumentSettingHelper<EnumeratedKeyedLoadBaselineDescriptor, 2, Register, Register, TaggedTaggedIndex>;

pub type ArgumentSettingHelperFastNewClosureBaselineDescriptor = ArgumentSettingHelperIsRegister_2<
    FastNewClosureBaselineDescriptor,
    0,
    Handle_2<SharedFunctionInfo>,
    register_x64::Register,
>;

pub type ArgumentSettingHelperFastNewFunctionContextEvalDescriptor =
    ArgumentSettingHelperIsRegister_2<FastNewFunctionContextEvalDescriptor, 0, Handle_2<ScopeInfo>, u32>;

pub type ArgumentSettingHelperFastNewFunctionContextFunctionDescriptor =
    ArgumentSettingHelperIsRegister_2<FastNewFunctionContextFunctionDescriptor, 0, Handle_2<ScopeInfo>, u32>;

pub type ArgumentSettingHelperFastNewFunctionContextFunctionWithCellsDescriptor =
    ArgumentSettingHelperIsRegister_2<FastNewFunctionContextFunctionWithCellsDescriptor, 0, Handle_2<ScopeInfo>, u32>;

pub type ArgumentSettingHelperForInNextDescriptor0 =
    ArgumentSettingHelperIsRegister_4<ForInNextDescriptor, 0, u32, Register, Register, Register, Register, Operand>;

pub type ArgumentSettingHelperForInNextDescriptor1 =
    ArgumentSettingHelperIsRegister_3<ForInNextDescriptor, 1, Register, Register, Register, Register, Operand>;

pub type ArgumentSettingHelperForInNextDescriptor2 =
    ArgumentSettingHelperIsRegister<ForInNextDescriptor, 2, Register, Register, Register, Operand>;

pub type ArgumentSettingHelperForInNextDescriptor3 =
    ArgumentSettingHelper<ForInNextDescriptor, 3, Register, Register, Operand>;

pub type ArgumentSettingHelperForInPrepareDescriptor =
    ArgumentSettingHelper<ForInPrepareDescriptor, 0, register_x64::Register, TaggedTaggedIndex, Operand>;

pub type ArgumentSettingHelperForOfNextBaselineDescriptor =
    ArgumentSettingHelper<ForOfNextBaselineDescriptor, 0, register_x64::Register, register_x64::Register, TaggedSmi>;

pub type ArgumentSettingHelperGetIteratorBaselineDescriptor =
    ArgumentSettingHelper<GetIteratorBaselineDescriptor, 0, Register, TaggedTaggedIndex, TaggedTaggedIndex>;

pub type ArgumentSettingHelperGetTemplateObjectDescriptor0 = ArgumentSettingHelperIsRegister<
    GetTemplateObjectDescriptor,
    0,
    Handle_2<SharedFunctionInfo>,
    Handle_2<HeapObject>,
    u32,
    Operand,
>;

pub type ArgumentSettingHelperGetTemplateObjectDescriptor1 =
    ArgumentSettingHelper<GetTemplateObjectDescriptor, 1, Handle_2<HeapObject>, u32, Operand>;

pub type ArgumentSettingHelperKeyedHasICBaselineDescriptor =
    ArgumentSettingHelper<KeyedHasICBaselineDescriptor, 0, register_x64::Register, Register, TaggedTaggedIndex>;

pub type ArgumentSettingHelperKeyedLoadBaselineDescriptor =
    ArgumentSettingHelper<KeyedLoadBaselineDescriptor, 0, Register, register_x64::Register, TaggedTaggedIndex>;

pub type ArgumentSettingHelperLoadBaselineDescriptor0 =
    ArgumentSettingHelper<LoadBaselineDescriptor, 0, Register, Handle_2<Name>, TaggedTaggedIndex>;

pub type ArgumentSettingHelperLoadBaselineDescriptor1 =
    ArgumentSettingHelperIsRegister_2<LoadBaselineDescriptor, 1, Handle_2<Name>, TaggedTaggedIndex>;

pub type ArgumentSettingHelperLoadFromContextCellDescriptor =
    ArgumentSettingHelper<LoadFromContextCellDescriptor, 0, register_x64::Register, register_x64::Register, TaggedSmi>;

pub type ArgumentSettingHelperLoadGlobalBaselineDescriptor =
    ArgumentSettingHelperIsRegister_2<LoadGlobalBaselineDescriptor, 0, Handle_2<Name>, TaggedTaggedIndex>;

pub type ArgumentSettingHelperLoadWithReceiverBaselineDescriptor0 = ArgumentSettingHelperIsRegister<
    LoadWithReceiverBaselineDescriptor,
    0,
    Register,
    register_x64::Register,
    Handle_2<Name>,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperLoadWithReceiverBaselineDescriptor1 = ArgumentSettingHelper<
    LoadWithReceiverBaselineDescriptor,
    1,
    register_x64::Register,
    Handle_2<Name>,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperLoadWithReceiverBaselineDescriptor2 =
    ArgumentSettingHelperIsRegister_2<LoadWithReceiverBaselineDescriptor, 2, Handle_2<Name>, TaggedTaggedIndex>;

pub type ArgumentSettingHelperLookupBaselineDescriptor =
    ArgumentSettingHelper<LookupBaselineDescriptor, 0, Handle_2<Name>, TaggedTaggedIndex, TaggedTaggedIndex>;

pub type ArgumentSettingHelperStoreBaselineDescriptorTaggedIndexTaggedName = ArgumentSettingHelperIsRegister<
    StoreBaselineDescriptor,
    0,
    Register,
    Handle_2<Name>,
    register_x64::Register,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperStoreBaselineDescriptorTaggedIndexTaggedRegister = ArgumentSettingHelperIsRegister<
    StoreBaselineDescriptor,
    0,
    Register,
    register_x64::Register,
    register_x64::Register,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperStoreBaselineDescriptorTaggedIndexTaggedRegister_2 = ArgumentSettingHelperIsRegister<
    StoreBaselineDescriptor,
    0,
    Register,
    Register,
    register_x64::Register,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperStoreBaselineDescriptorName =
    ArgumentSettingHelper<StoreBaselineDescriptor, 1, Handle_2<Name>, register_x64::Register, TaggedTaggedIndex>;

pub type ArgumentSettingHelperStoreBaselineDescriptorTaggedIndex = ArgumentSettingHelper<
    StoreBaselineDescriptor,
    1,
    register_x64::Register,
    register_x64::Register,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperStoreBaselineDescriptorTaggedIndex_2 =
    ArgumentSettingHelper<StoreBaselineDescriptor, 1, Register, register_x64::Register, TaggedTaggedIndex>;

pub type ArgumentSettingHelperStoreContextElementBaselineDescriptor0 = ArgumentSettingHelperIsRegister<
    StoreContextElementBaselineDescriptor,
    0,
    register_x64::Register,
    register_x64::Register,
    TaggedSmi,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperStoreContextElementBaselineDescriptor1 = ArgumentSettingHelper<
    StoreContextElementBaselineDescriptor,
    1,
    register_x64::Register,
    TaggedSmi,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperStoreGlobalBaselineDescriptor =
    ArgumentSettingHelper<StoreGlobalBaselineDescriptor, 0, Handle_2<Name>, register_x64::Register, TaggedTaggedIndex>;

pub type ArgumentSettingHelperSuspendGeneratorBaselineDescriptor0 =
    ArgumentSettingHelperIsRegister<SuspendGeneratorBaselineDescriptor, 0, register_x64::Register, i32, i32, i32>;

pub type ArgumentSettingHelperSuspendGeneratorBaselineDescriptor1 =
    ArgumentSettingHelper<SuspendGeneratorBaselineDescriptor, 1, i32, i32, i32>;

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy, Args1: Copy, Args2: Copy>
    ArgumentSettingHelper<Descriptor, ARG_INDEX, Args0, Args1, Args2>
{
    #[inline]
    pub unsafe fn set<T: Copy, const N: i32, U: Copy>(
        masm: Ptr<BaselineAssembler>,
        arg: Args0,
        args: Args1,
        args_2: Args2,
    ) where
        StaticCallInterfaceDescriptor<Descriptor>: GetRegisterParameter,
        BaselineAssembler: Move<Args0>,
        T: SetI32<Args1, Args2, N, U>,
    {
        let target =
            <StaticCallInterfaceDescriptor<Descriptor> as GetRegisterParameter>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_with_2_args(target, args, args_2);
        <BaselineAssembler as Move<Args0>>::move_(&masm, target, arg);
        <T as SetI32<Args1, Args2, N, U>>::set(masm, args, args_2);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy, Args1: Copy>
    ArgumentSettingHelperIsRegister_2<Descriptor, ARG_INDEX, Args0, Args1>
{
    #[inline]
    pub unsafe fn set<T: Copy>(masm: Ptr<BaselineAssembler>, arg: Args0, args: Args1)
    where
        StaticCallInterfaceDescriptor<Descriptor>: GetRegisterParameter,
        BaselineAssembler: Move<Args0>,
        T: Set<Args1, 0>,
    {
        let target =
            <StaticCallInterfaceDescriptor<Descriptor> as GetRegisterParameter>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_with_arg(target, args);
        <BaselineAssembler as Move<Args0>>::move_(&masm, target, arg);
        <T as Set<Args1, 0>>::set(masm, args);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy> ArgumentSettingHelper_2<Descriptor, ARG_INDEX, Args0> {
    #[inline]
    pub unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Args0)
    where
        StaticCallInterfaceDescriptor<Descriptor>: GetRegisterParameter,
        BaselineAssembler: Move<Args0>,
    {
        let target =
            <StaticCallInterfaceDescriptor<Descriptor> as GetRegisterParameter>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber(target);
        <BaselineAssembler as Move<Args0>>::move_(&masm, target, arg);
    }
}

impl<
    Descriptor: Copy,
    const ARG_INDEX: i32,
    Args0: Copy,
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    Args4: Copy,
    Args5: Copy,
> ArgumentSettingHelperIsRegister_4<Descriptor, ARG_INDEX, Args0, Args1, Args2, Args3, Args4, Args5>
{
    #[inline]
    pub unsafe fn set<const N: i32, const M: i32, const K: i32, const L: i32, T: Copy, U: Copy, V: Copy>(
        masm: Ptr<BaselineAssembler>,
        arg: Args0,
        args: Args1,
        args_2: Args2,
        args_3: Args3,
        args_4: Args4,
        args_5: Args5,
    ) where
        StaticCallInterfaceDescriptor<Descriptor>: GetRegisterParameter,
        BaselineAssembler: Move<Args0>,
        ArgumentSettingHelperIsRegister_3<Descriptor, N, Args1, Args2, Args3, Args4, Args5>:
            SetWith4Args<Args1, Args2, Args3, Args4, Args5, M, K, L, T, U, V, 0>,
    {
        let target =
            <StaticCallInterfaceDescriptor<Descriptor> as GetRegisterParameter>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_with_5_args(target, args, args_2, args_3, args_4, args_5);
        <BaselineAssembler as Move<Args0>>::move_(&masm, target, arg);
        <ArgumentSettingHelperIsRegister_3<Descriptor, N, Args1, Args2, Args3, Args4, Args5> as SetWith4Args<
            Args1,
            Args2,
            Args3,
            Args4,
            Args5,
            M,
            K,
            L,
            T,
            U,
            V,
            0,
        >>::set(masm, args, args_2, args_3, args_4, args_5);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy>
    ArgumentSettingHelperIsRegister_3<Descriptor, ARG_INDEX, Args0, Args1, Args2, Args3, Args4>
{
    #[inline]
    pub unsafe fn set<const N: i32, const M: i32, const K: i32, const L: i32, T: Copy, U: Copy, V: Copy>(
        masm: Ptr<BaselineAssembler>,
        arg: Args0,
        args: Args1,
        args_2: Args2,
        args_3: Args3,
        args_4: Args4,
    ) where
        StaticCallInterfaceDescriptor<Descriptor>: GetRegisterParameter,
        BaselineAssembler: Move<Args0>,
        ArgumentSettingHelperIsRegister<Descriptor, N, Args1, Args2, Args3, Args4>:
            SetWith3Args<Args1, Args2, Args3, Args4, M, K, L, T, U, V>,
    {
        let target =
            <StaticCallInterfaceDescriptor<Descriptor> as GetRegisterParameter>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_with_4_args(target, args, args_2, args_3, args_4);
        <BaselineAssembler as Move<Args0>>::move_(&masm, target, arg);
        <ArgumentSettingHelperIsRegister<Descriptor, N, Args1, Args2, Args3, Args4> as SetWith3Args<
            Args1,
            Args2,
            Args3,
            Args4,
            M,
            K,
            L,
            T,
            U,
            V,
        >>::set(masm, args, args_2, args_3, args_4);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy>
    ArgumentSettingHelperIsRegister<Descriptor, ARG_INDEX, Args0, Args1, Args2, Args3>
{
    #[inline]
    pub unsafe fn set<const N: i32, const M: i32, const K: i32, T: Copy, U: Copy>(
        masm: Ptr<BaselineAssembler>,
        arg: Args0,
        args: Args1,
        args_2: Args2,
        args_3: Args3,
    ) where
        StaticCallInterfaceDescriptor<Descriptor>: GetRegisterParameter,
        BaselineAssembler: Move<Args0>,
        ArgumentSettingHelper<Descriptor, N, Args1, Args2, Args3>: SetWith2Args<Args1, Args2, Args3, M, K, T, U>,
    {
        let target =
            <StaticCallInterfaceDescriptor<Descriptor> as GetRegisterParameter>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_with_3_args(target, args, args_2, args_3);
        <BaselineAssembler as Move<Args0>>::move_(&masm, target, arg);
        <ArgumentSettingHelper<Descriptor, N, Args1, Args2, Args3> as SetWith2Args<Args1, Args2, Args3, M, K, T, U>>::set(masm, args, args_2, args_3);
    }
}

impl ArgumentSettingHelper_2<BaselineOutOfLinePrologueDescriptor, 5, Handle_2<BytecodeArray>> {
    #[inline]
    pub unsafe fn set_5(masm: Ptr<BaselineAssembler>, arg: Handle_2<BytecodeArray>) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::get_register_parameter_baseline_out_of_line_prologue_descriptor(5);
        check_setting_doesnt_clobber(target);
        masm.move_heap_object(target, Handle_2::from_handle(arg));
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32> ArgumentSettingHelper_2<Descriptor, ARG_INDEX, u32> {
    #[inline]
    pub unsafe fn set_u32(masm: Ptr<BaselineAssembler>, arg: u32)
    where
        StaticCallInterfaceDescriptor<Descriptor>: GetRegisterParameter,
    {
        let target =
            <StaticCallInterfaceDescriptor<Descriptor> as GetRegisterParameter>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber(target);
        masm.move_i32(target, arg as i32);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args1: Copy, Args2: Copy>
    ArgumentSettingHelper<Descriptor, ARG_INDEX, u32, Args1, Args2>
{
    #[inline]
    pub unsafe fn set_u32<T: Copy, const N: i32, U: Copy>(
        masm: Ptr<BaselineAssembler>,
        arg: u32,
        args: Args1,
        args_2: Args2,
    ) where
        StaticCallInterfaceDescriptor<Descriptor>: GetRegisterParameter,
        T: SetI32<Args1, Args2, N, U>,
    {
        let target =
            <StaticCallInterfaceDescriptor<Descriptor> as GetRegisterParameter>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_with_2_args(target, args, args_2);
        masm.move_i32(target, arg as i32);
        <T as SetI32<Args1, Args2, N, U>>::set(masm, args, args_2);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy>
    ArgumentSettingHelperIsRegister_3<Descriptor, ARG_INDEX, u32, Args1, Args2, Args3, Args4>
{
    #[inline]
    pub unsafe fn set_u32<const N: i32, const M: i32, const K: i32, T: Copy, U: Copy>(
        masm: Ptr<BaselineAssembler>,
        arg: u32,
        args: Args1,
        args_2: Args2,
        args_3: Args3,
        args_4: Args4,
    ) where
        ArgumentSettingHelperIsRegister<Descriptor, N, Args1, Args2, Args3, Args4>:
            SetWith3Args<Args1, Args2, Args3, Args4, M, K, 0, T, U, ()>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_with_4_args(target, args, args_2, args_3, args_4);
        masm.move_i32(target, arg as i32);
        <ArgumentSettingHelperIsRegister<Descriptor, N, Args1, Args2, Args3, Args4> as SetWith3Args<
            Args1,
            Args2,
            Args3,
            Args4,
            M,
            K,
            0,
            T,
            U,
            (),
        >>::set(masm, args, args_2, args_3, args_4);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args1: Copy, Args2: Copy, Args3: Copy>
    ArgumentSettingHelperIsRegister<Descriptor, ARG_INDEX, u32, Args1, Args2, Args3>
{
    #[inline]
    pub unsafe fn set_u32<T: Copy, const N: i32, const M: i32, U: Copy, V: Copy>(
        masm: Ptr<BaselineAssembler>,
        arg: u32,
        args: Args1,
        args_2: Args2,
        args_3: Args3,
    ) where
        StaticCallInterfaceDescriptor<Descriptor>: GetRegisterParameter,
        T: SetWith2Args<Args1, Args2, Args3, N, M, U, V>,
    {
        let target =
            <StaticCallInterfaceDescriptor<Descriptor> as GetRegisterParameter>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_with_3_args(target, args, args_2, args_3);
        masm.move_i32(target, arg as i32);
        <T as SetWith2Args<Args1, Args2, Args3, N, M, U, V>>::set(masm, args, args_2, args_3);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args1: Copy>
    ArgumentSettingHelperIsRegister_2<Descriptor, ARG_INDEX, u32, Args1>
{
    #[inline]
    pub unsafe fn set_u32<T: Copy, const N: i32>(masm: Ptr<BaselineAssembler>, arg: u32, args: Args1)
    where
        T: Set<Args1, N>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_with_arg(target, args);
        masm.move_i32(target, arg as i32);
        <T as Set<Args1, N>>::set(masm, args);
    }
}

impl ArgumentSettingHelperConstructWithSpreadBaselineDescriptor0 {
    #[inline]
    pub unsafe fn set(
        masm: Ptr<BaselineAssembler>,
        arg: Register,
        args: register_x64::Register,
        args_2: u32,
        args_3: Register,
        args_4: TaggedTaggedIndex,
        args_5: RootIndex,
        args_6: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<ConstructWithSpreadBaselineDescriptor>::get_register_parameter(0);
        check_setting_doesnt_clobber_u32(target, args, args_2, args_3, args_4, args_5, args_6);
        masm.move_(target, arg);
        ArgumentSettingHelperConstructWithSpreadBaselineDescriptor1::set::<
            2,
            3,
            4,
            { ConstructWithSpreadBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 },
            ArgumentSettingHelperNoIsRegister<ConstructWithSpreadBaselineDescriptor, 5, RootIndex, RegisterList>,
            PushHelperRegisterList,
            (),
        >(masm, args, args_2, args_3, args_4, args_5, args_6);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, T: Copy, Args1: Copy>
    ArgumentSettingHelperIsRegister_2<Descriptor, ARG_INDEX, Handle_2<T>, Args1>
{
    #[inline]
    pub unsafe fn set_handle<const N: i32>(masm: Ptr<BaselineAssembler>, arg: Handle_2<T>, args: Args1)
    where
        StaticCallInterfaceDescriptor<Descriptor>: GetRegisterParameter,
        ArgumentSettingHelper_2<Descriptor, N, Args1>: Set<Args1, 0>,
    {
        let target =
            <StaticCallInterfaceDescriptor<Descriptor> as GetRegisterParameter>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_with_arg(target, args);
        masm.move_heap_object(target, Handle_2::from_handle(arg));
        <ArgumentSettingHelper_2<Descriptor, N, Args1> as Set<Args1, 0>>::set(masm, args);
    }
}

impl ArgumentSettingHelperForInNextDescriptor0 {
    #[inline]
    pub unsafe fn set_for_in_next_descriptor(
        masm: Ptr<BaselineAssembler>,
        arg: u32,
        args: Register,
        args_2: Register,
        args_3: Register,
        args_4: Register,
        args_5: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor::<ForInNextDescriptor>::get_register_parameter(0);
        check_setting_doesnt_clobber_with_5_args(target, args, args_2, args_3, args_4, args_5);
        masm.move_i32(target, arg as i32);
        ArgumentSettingHelperForInNextDescriptor1::set::<
            2,
            3,
            4,
            0,
            ArgumentSettingHelper_3<ForInNextDescriptor, 5, Operand>,
            (),
            (),
        >(masm, args, args_2, args_3, args_4, args_5);
    }
}

impl ArgumentSettingHelperGetTemplateObjectDescriptor0 {
    #[inline]
    pub unsafe fn set_0(
        masm: Ptr<BaselineAssembler>,
        arg: Handle_2<SharedFunctionInfo>,
        args: Handle_2<HeapObject>,
        args_2: u32,
        args_3: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor::<GetTemplateObjectDescriptor>::get_register_parameter(0);
        check_setting_doesnt_clobber_with_3_args(target, args, args_2, args_3);
        masm.move_heap_object(target, Handle_2::from_handle(arg));
        ArgumentSettingHelperGetTemplateObjectDescriptor1::set::<
            ArgumentSettingHelperIsRegister_2<GetTemplateObjectDescriptor, 2, u32, Operand>,
            0,
            ArgumentSettingHelper_2<GetTemplateObjectDescriptor, 3, Operand>,
        >(masm, args, args_2, args_3);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args1: Copy>
    ArgumentSettingHelper<Descriptor, ARG_INDEX, Handle_2<Name>, Args1, TaggedTaggedIndex>
{
    #[inline]
    pub unsafe fn set_name<const N: i32, const M: i32>(
        masm: Ptr<BaselineAssembler>,
        arg: Handle_2<Name>,
        args: Args1,
        args_2: TaggedTaggedIndex,
    ) where
        StaticCallInterfaceDescriptor<Descriptor>: GetRegisterParameter,
        BaselineAssembler: Move<Args1>,
    {
        let target =
            <StaticCallInterfaceDescriptor<Descriptor> as GetRegisterParameter>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_with_2_args(target, args, args_2);
        masm.move_heap_object(target, Handle_2::from_handle(arg));
        ArgumentSettingHelperIsRegister_2::<Descriptor, N, Args1, TaggedTaggedIndex>::set::<
            ArgumentSettingHelper_2<Descriptor, M, TaggedTaggedIndex>,
        >(masm, args, args_2);
    }
}

pub trait Move<T>: Sized {
    unsafe fn move_(&self, output: register_x64::Register, value: T);
}

pub trait SetWith2Args<Args0, Args1, Args2, const N: i32, const M: i32, T, U>: Sized {
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Args0, args: Args1, args_2: Args2);
}

pub trait SetI32<Args0, Args1, const N: i32, T>: Sized {
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Args0, args: Args1);
}

pub trait Set<Args0, const N: i32>: Sized {
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Args0);
}

pub trait SetWith4Args<
    Args0,
    Args1,
    Args2,
    Args3,
    Args4,
    const N: i32,
    const M: i32,
    const K: i32,
    T,
    U,
    V,
    const L: i32,
>: Sized
{
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Args0, args: Args1, args_2: Args2, args_3: Args3, args_4: Args4);
}

pub trait SetWith3Args<Args0, Args1, Args2, Args3, const N: i32, const M: i32, const K: i32, T, U, V>: Sized {
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Args0, args: Args1, args_2: Args2, args_3: Args3);
}

pub trait GetRegisterParameter: Sized {
    unsafe fn get_register_parameter(i: i32) -> register_x64::Register;
}

impl<T: Copy, U: Copy, V: Copy, const N: i32, const M: i32, const K: i32, W: Copy>
    SetWith2Args<register_x64::Register, T, U, M, K, W, ()>
    for ArgumentSettingHelper<V, N, register_x64::Register, T, U>
where
    StaticCallInterfaceDescriptor<V>: GetRegisterParameter,
    ArgumentSettingHelperIsRegister_2<V, M, T, U>: SetI32<T, U, K, W>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: register_x64::Register, args: T, args_2: U) {
        ArgumentSettingHelper::<V, N, register_x64::Register, T, U>::set::<
            ArgumentSettingHelperIsRegister_2<V, M, T, U>,
            K,
            W,
        >(masm, arg, args, args_2)
    }
}

impl<T: Copy, U: Copy, V: Copy, const N: i32, const M: i32, const K: i32> SetWith2Args<i32, T, U, M, K, (), ()>
    for ArgumentSettingHelper<V, N, i32, T, U>
where
    StaticCallInterfaceDescriptor<V>: GetRegisterParameter,
    ArgumentSettingHelperIsRegister_2<V, M, T, U>: SetI32<T, U, K, ()>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: i32, args: T, args_2: U) {
        ArgumentSettingHelper::<V, N, i32, T, U>::set::<ArgumentSettingHelperIsRegister_2<V, M, T, U>, K, ()>(
            masm, arg, args, args_2,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, const N: i32, const M: i32, const K: i32, W: Copy>
    SetWith2Args<Register, T, U, M, K, W, ()> for ArgumentSettingHelper<V, N, Register, T, U>
where
    StaticCallInterfaceDescriptor<V>: GetRegisterParameter,
    ArgumentSettingHelperIsRegister_2<V, M, T, U>: SetI32<T, U, K, W>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Register, args: T, args_2: U) {
        ArgumentSettingHelper::<V, N, Register, T, U>::set::<ArgumentSettingHelperIsRegister_2<V, M, T, U>, K, W>(
            masm, arg, args, args_2,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, const N: i32, W: Copy, const M: i32, X: Copy>
    SetWith2Args<TaggedTaggedIndex, T, U, M, 0, W, X> for ArgumentSettingHelper<V, N, TaggedTaggedIndex, T, U>
where
    StaticCallInterfaceDescriptor<V>: GetRegisterParameter,
    W: SetI32<T, U, M, X>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: TaggedTaggedIndex, args: T, args_2: U) {
        ArgumentSettingHelper::<V, N, TaggedTaggedIndex, T, U>::set::<W, M, X>(masm, arg, args, args_2)
    }
}

rt::forward!(ArgumentSettingHelperGetTemplateObjectDescriptor1 as SetWith2Args<Handle_2<HeapObject>, u32, Operand, 0, 0, (), ()>: set(masm: Ptr<BaselineAssembler>, arg: Handle_2<HeapObject>, args: u32, args_2: Operand) = Self::set::<ArgumentSettingHelperIsRegister_2<GetTemplateObjectDescriptor, 2, u32, Operand>, 0, ArgumentSettingHelper_2<GetTemplateObjectDescriptor, 3, Operand>>);

impl<T: Copy, U: Copy, const N: i32, const M: i32> SetI32<i32, T, M, ()>
    for ArgumentSettingHelperIsRegister_2<U, N, i32, T>
where
    StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
    ArgumentSettingHelper_2<U, M, T>: Set<T, 0>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: i32, args: T) {
        ArgumentSettingHelperIsRegister_2::<U, N, i32, T>::set::<ArgumentSettingHelper_2<U, M, T>>(masm, arg, args)
    }
}

impl<T: Copy, U: Copy, const N: i32, const M: i32> SetI32<register_x64::Register, T, M, ()>
    for ArgumentSettingHelperIsRegister_2<U, N, register_x64::Register, T>
where
    StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
    ArgumentSettingHelper_2<U, M, T>: Set<T, 0>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: register_x64::Register, args: T) {
        ArgumentSettingHelperIsRegister_2::<U, N, register_x64::Register, T>::set::<ArgumentSettingHelper_2<U, M, T>>(
            masm, arg, args,
        )
    }
}

impl<T: Copy, U: Copy, const N: i32, const M: i32> SetI32<TaggedSmi, T, M, ()>
    for ArgumentSettingHelperIsRegister_2<U, N, TaggedSmi, T>
where
    StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
    ArgumentSettingHelper_2<U, M, T>: Set<T, 0>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: TaggedSmi, args: T) {
        ArgumentSettingHelperIsRegister_2::<U, N, TaggedSmi, T>::set::<ArgumentSettingHelper_2<U, M, T>>(
            masm, arg, args,
        )
    }
}

impl<T: Copy> SetI32<Handle_2<HeapObject>, TaggedSmi, 0, ()>
    for ArgumentSettingHelperIsRegister_2<T, 2, Handle_2<HeapObject>, TaggedSmi>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Handle_2<HeapObject>, args: TaggedSmi) {
        ArgumentSettingHelperIsRegister_2::<T, 2, Handle_2<HeapObject>, TaggedSmi>::set::<
            ArgumentSettingHelper_2<T, 3, TaggedSmi>,
        >(masm, arg, args)
    }
}

impl<T: Copy, U: Copy> SetI32<Operand, T, 0, ()> for ArgumentSettingHelperIsRegister_2<U, 0, Operand, T>
where
    StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
    ArgumentSettingHelper_2<U, 1, T>: Set<T, 0>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Operand, args: T) {
        ArgumentSettingHelperIsRegister_2::<U, 0, Operand, T>::set::<ArgumentSettingHelper_2<U, 1, T>>(masm, arg, args)
    }
}

impl<T: Copy, U: Copy, const N: i32, V: Copy> SetI32<Register, T, 0, V>
    for ArgumentSettingHelperIsRegister_2<U, N, Register, T>
where
    StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
    V: Set<T, 0>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Register, args: T) {
        ArgumentSettingHelperIsRegister_2::<U, N, Register, T>::set::<V>(masm, arg, args)
    }
}

impl<T: Copy, U: Copy> SetI32<TaggedTaggedIndex, T, 0, ()>
    for ArgumentSettingHelperIsRegister_2<U, 1, TaggedTaggedIndex, T>
where
    StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
    ArgumentSettingHelper_2<U, 2, T>: Set<T, 0>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: TaggedTaggedIndex, args: T) {
        ArgumentSettingHelperIsRegister_2::<U, 1, TaggedTaggedIndex, T>::set::<ArgumentSettingHelper_2<U, 2, T>>(
            masm, arg, args,
        )
    }
}

impl<T: Copy, const N: i32> Set<register_x64::Register, 0> for ArgumentSettingHelper_2<T, N, register_x64::Register>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: register_x64::Register) {
        ArgumentSettingHelper_2::<T, N, register_x64::Register>::set(masm, arg)
    }
}

impl<T: Copy, const N: i32> Set<i32, 0> for ArgumentSettingHelper_2<T, N, i32>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: i32) { ArgumentSettingHelper_2::<T, N, i32>::set(masm, arg) }
}

impl<T: Copy, const N: i32> Set<TaggedTaggedIndex, 0> for ArgumentSettingHelper_2<T, N, TaggedTaggedIndex>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: TaggedTaggedIndex) {
        ArgumentSettingHelper_2::<T, N, TaggedTaggedIndex>::set(masm, arg)
    }
}

impl<T: Copy, const N: i32> Set<TaggedSmi, 0> for ArgumentSettingHelper_2<T, N, TaggedSmi>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: TaggedSmi) {
        ArgumentSettingHelper_2::<T, N, TaggedSmi>::set(masm, arg)
    }
}

impl<T: Copy, const N: i32> Set<Register, 0> for ArgumentSettingHelper_2<T, N, Register>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Register) {
        ArgumentSettingHelper_2::<T, N, Register>::set(masm, arg)
    }
}

rt::forward!(ArgumentSettingHelper_2<CreateIterResultObjectDescriptor, 1, RootIndex> as Set<RootIndex, 0>: set(masm: Ptr<BaselineAssembler>, arg: RootIndex) = Self::set);

impl<T: Copy, const N: i32> Set<Operand, 0> for ArgumentSettingHelper_2<T, N, Operand>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Operand) {
        ArgumentSettingHelper_2::<T, N, Operand>::set(masm, arg)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: i32, const M: i32, const K: i32, Z: Copy, T2: Copy>
    SetWith5Args<register_x64::Register, T, U, V, W, X, M, K, Z, T2, ()>
    for ArgumentSettingHelperIsRegister_4<Y, N, register_x64::Register, T, U, V, W, X>
where
    StaticCallInterfaceDescriptor<Y>: GetRegisterParameter,
    ArgumentSettingHelperIsRegister_3<Y, M, T, U, V, W, X>: SetWith4Args<T, U, V, W, X, 3, 4, K, Z, T2, (), 0>,
{
    #[inline(always)]
    unsafe fn set(
        masm: Ptr<BaselineAssembler>,
        arg: register_x64::Register,
        args: T,
        args_2: U,
        args_3: V,
        args_4: W,
        args_5: X,
    ) {
        ArgumentSettingHelperIsRegister_4::<Y, N, register_x64::Register, T, U, V, W, X>::set::<M, 3, 4, K, Z, T2, ()>(
            masm, arg, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: i32, const M: i32, Y: Copy, Z: Copy, T2: Copy>
    SetWith5Args<Register, T, u32, U, V, W, N, M, Y, Z, T2>
    for ArgumentSettingHelperIsRegister_4<X, 0, Register, T, u32, U, V, W>
where
    StaticCallInterfaceDescriptor<X>: GetRegisterParameter,
    ArgumentSettingHelperIsRegister_3<X, 1, T, u32, U, V, W>: SetWith4Args<T, u32, U, V, W, N, M, 0, Y, Z, T2, 0>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Register, args: T, args_2: u32, args_3: U, args_4: V, args_5: W) {
        ArgumentSettingHelperIsRegister_4::<X, 0, Register, T, u32, U, V, W>::set::<1, N, M, 0, Y, Z, T2>(
            masm, arg, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: i32, const M: i32, const K: i32, Y: Copy, Z: Copy, T2: Copy>
    SetWith4Args<register_x64::Register, T, U, V, W, N, M, K, Y, Z, T2, 0>
    for ArgumentSettingHelperIsRegister_3<X, 1, register_x64::Register, T, U, V, W>
where
    StaticCallInterfaceDescriptor<X>: GetRegisterParameter,
    ArgumentSettingHelperIsRegister<X, 2, T, U, V, W>: SetWith3Args<T, U, V, W, N, M, K, Y, Z, T2>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: register_x64::Register, args: T, args_2: U, args_3: V, args_4: W) {
        ArgumentSettingHelperIsRegister_3::<X, 1, register_x64::Register, T, U, V, W>::set::<2, N, M, K, Y, Z, T2>(
            masm, arg, args, args_2, args_3, args_4,
        )
    }
}

impl<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    Y: Copy,
    Z: Copy,
    T2: Copy,
> SetWith4Args<Register, T, U, V, W, M, K, L, Y, Z, T2, N2>
    for ArgumentSettingHelperIsRegister_3<X, N, Register, T, U, V, W>
where
    StaticCallInterfaceDescriptor<X>: GetRegisterParameter,
    ArgumentSettingHelperIsRegister<X, M, T, U, V, W>: SetWith3Args<T, U, V, W, K, L, N2, Y, Z, T2>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Register, args: T, args_2: U, args_3: V, args_4: W) {
        ArgumentSettingHelperIsRegister_3::<X, N, Register, T, U, V, W>::set::<M, K, L, N2, Y, Z, T2>(
            masm, arg, args, args_2, args_3, args_4,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: i32, const M: i32, const K: i32, const L: i32, X: Copy, Y: Copy>
    SetWith3Args<register_x64::Register, T, U, V, M, K, L, X, Y, ()>
    for ArgumentSettingHelperIsRegister<W, N, register_x64::Register, T, U, V>
where
    StaticCallInterfaceDescriptor<W>: GetRegisterParameter,
    ArgumentSettingHelper<W, M, T, U, V>: SetWith2Args<T, U, V, K, L, X, Y>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: register_x64::Register, args: T, args_2: U, args_3: V) {
        ArgumentSettingHelperIsRegister::<W, N, register_x64::Register, T, U, V>::set::<M, K, L, X, Y>(
            masm, arg, args, args_2, args_3,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: i32, const M: i32, const K: i32, const L: i32, X: Copy, Y: Copy>
    SetWith3Args<Register, T, U, V, M, K, L, X, Y, ()> for ArgumentSettingHelperIsRegister<W, N, Register, T, U, V>
where
    StaticCallInterfaceDescriptor<W>: GetRegisterParameter,
    ArgumentSettingHelper<W, M, T, U, V>: SetWith2Args<T, U, V, K, L, X, Y>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Register, args: T, args_2: U, args_3: V) {
        ArgumentSettingHelperIsRegister::<W, N, Register, T, U, V>::set::<M, K, L, X, Y>(
            masm, arg, args, args_2, args_3,
        )
    }
}

impl<T: Copy, U: Copy> SetWith3Args<Operand, TaggedTaggedIndex, Handle_2<T>, TaggedSmi, 0, 0, 0, (), (), ()>
    for ArgumentSettingHelperIsRegister<U, 0, Operand, TaggedTaggedIndex, Handle_2<T>, TaggedSmi>
where
    StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
    ArgumentSettingHelperIsRegister_2<U, 2, Handle_2<T>, TaggedSmi>: SetI32<Handle_2<T>, TaggedSmi, 0, ()>,
{
    #[inline(always)]
    unsafe fn set(
        masm: Ptr<BaselineAssembler>,
        arg: Operand,
        args: TaggedTaggedIndex,
        args_2: Handle_2<T>,
        args_3: TaggedSmi,
    ) {
        ArgumentSettingHelperIsRegister::<U, 0, Operand, TaggedTaggedIndex, Handle_2<T>, TaggedSmi>::set::<
            1,
            0,
            0,
            ArgumentSettingHelperIsRegister_2<U, 2, Handle_2<T>, TaggedSmi>,
            (),
        >(masm, arg, args, args_2, args_3)
    }
}

rt::forward!(ArgumentSettingHelper_2<BaselineOutOfLinePrologueDescriptor, 5, Handle_2<BytecodeArray>> as Set<Handle_2<BytecodeArray>, 0>: set(masm: Ptr<BaselineAssembler>, arg: Handle_2<BytecodeArray>) = Self::set_5);

impl<Descriptor: Copy, const ARG_INDEX: i32> Set<u32, 0> for ArgumentSettingHelper_2<Descriptor, ARG_INDEX, u32>
where
    StaticCallInterfaceDescriptor<Descriptor>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: u32) {
        ArgumentSettingHelper_2::<Descriptor, ARG_INDEX, u32>::set_u32(masm, arg)
    }
}

impl<Args1: Copy, Args2: Copy, Descriptor: Copy, const ARG_INDEX: i32, T: Copy, const N: i32, U: Copy>
    SetWith2Args<u32, Args1, Args2, N, 0, T, U> for ArgumentSettingHelper<Descriptor, ARG_INDEX, u32, Args1, Args2>
where
    StaticCallInterfaceDescriptor<Descriptor>: GetRegisterParameter,
    T: SetI32<Args1, Args2, N, U>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: u32, args: Args1, args_2: Args2) {
        ArgumentSettingHelper::<Descriptor, ARG_INDEX, u32, Args1, Args2>::set_u32::<T, N, U>(masm, arg, args, args_2)
    }
}

impl<
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    Args4: Copy,
    Descriptor: Copy,
    const ARG_INDEX: i32,
    const N: i32,
    const M: i32,
    const K: i32,
    T: Copy,
    U: Copy,
> SetWith4Args<u32, Args1, Args2, Args3, Args4, N, M, K, T, U, (), 0>
    for ArgumentSettingHelperIsRegister_3<Descriptor, ARG_INDEX, u32, Args1, Args2, Args3, Args4>
where
    ArgumentSettingHelperIsRegister<Descriptor, N, Args1, Args2, Args3, Args4>:
        SetWith3Args<Args1, Args2, Args3, Args4, M, K, 0, T, U, ()>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: u32, args: Args1, args_2: Args2, args_3: Args3, args_4: Args4) {
        ArgumentSettingHelperIsRegister_3::<Descriptor, ARG_INDEX, u32, Args1, Args2, Args3, Args4>::set_u32::<
            N,
            M,
            K,
            T,
            U,
        >(masm, arg, args, args_2, args_3, args_4)
    }
}

impl<
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    Descriptor: Copy,
    const ARG_INDEX: i32,
    T: Copy,
    const N: i32,
    const M: i32,
    U: Copy,
    V: Copy,
> SetWith3Args<u32, Args1, Args2, Args3, N, M, 0, T, U, V>
    for ArgumentSettingHelperIsRegister<Descriptor, ARG_INDEX, u32, Args1, Args2, Args3>
where
    StaticCallInterfaceDescriptor<Descriptor>: GetRegisterParameter,
    T: SetWith2Args<Args1, Args2, Args3, N, M, U, V>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: u32, args: Args1, args_2: Args2, args_3: Args3) {
        ArgumentSettingHelperIsRegister::<Descriptor, ARG_INDEX, u32, Args1, Args2, Args3>::set_u32::<T, N, M, U, V>(
            masm, arg, args, args_2, args_3,
        )
    }
}

impl<Args1: Copy, Descriptor: Copy, const ARG_INDEX: i32, T: Copy, const N: i32> SetI32<u32, Args1, N, T>
    for ArgumentSettingHelperIsRegister_2<Descriptor, ARG_INDEX, u32, Args1>
where
    T: Set<Args1, N>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: u32, args: Args1) {
        ArgumentSettingHelperIsRegister_2::<Descriptor, ARG_INDEX, u32, Args1>::set_u32::<T, N>(masm, arg, args)
    }
}

impl<T: Copy> SetI32<Handle_2<ObjectBoilerplateDescription>, TaggedSmi, 0, ()>
    for ArgumentSettingHelperIsRegister_2<T, 2, Handle_2<ObjectBoilerplateDescription>, TaggedSmi>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Handle_2<ObjectBoilerplateDescription>, args: TaggedSmi) {
        ArgumentSettingHelperIsRegister_2::<T, 2, Handle_2<ObjectBoilerplateDescription>, TaggedSmi>::set_handle::<3>(
            masm, arg, args,
        )
    }
}

rt::forward!(ArgumentSettingHelperFastNewClosureBaselineDescriptor as SetI32<Handle_2<SharedFunctionInfo>, register_x64::Register, 0, ()>: set(masm: Ptr<BaselineAssembler>, arg: Handle_2<SharedFunctionInfo>, args: register_x64::Register) = Self::set_handle::<1>);

impl<T: Copy> SetI32<Handle_2<ScopeInfo>, u32, 0, ()>
    for ArgumentSettingHelperIsRegister_2<T, 0, Handle_2<ScopeInfo>, u32>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Handle_2<ScopeInfo>, args: u32) {
        ArgumentSettingHelperIsRegister_2::<T, 0, Handle_2<ScopeInfo>, u32>::set_handle::<1>(masm, arg, args)
    }
}

impl<T: Copy, const N: i32, const M: i32> SetI32<Handle_2<Name>, TaggedTaggedIndex, M, ()>
    for ArgumentSettingHelperIsRegister_2<T, N, Handle_2<Name>, TaggedTaggedIndex>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Handle_2<Name>, args: TaggedTaggedIndex) {
        ArgumentSettingHelperIsRegister_2::<T, N, Handle_2<Name>, TaggedTaggedIndex>::set_handle::<M>(masm, arg, args)
    }
}

rt::forward!(ArgumentSettingHelperForInNextDescriptor0 as SetWith5Args<u32, Register, Register, Register, Register, Operand, 0, 0, (), (), ()>: set(masm: Ptr<BaselineAssembler>, arg: u32, args: Register, args_2: Register, args_3: Register, args_4: Register, args_5: Operand) = Self::set_for_in_next_descriptor);
rt::forward!(ArgumentSettingHelperGetTemplateObjectDescriptor0 as SetWith3Args<Handle_2<SharedFunctionInfo>, Handle_2<HeapObject>, u32, Operand, 0, 0, 0, (), (), ()>: set(masm: Ptr<BaselineAssembler>, arg: Handle_2<SharedFunctionInfo>, args: Handle_2<HeapObject>, args_2: u32, args_3: Operand) = Self::set_0);

impl<Args1: Copy, Descriptor: Copy, const ARG_INDEX: i32, const N: i32, const M: i32>
    SetWith2Args<Handle_2<Name>, Args1, TaggedTaggedIndex, N, M, (), ()>
    for ArgumentSettingHelper<Descriptor, ARG_INDEX, Handle_2<Name>, Args1, TaggedTaggedIndex>
where
    StaticCallInterfaceDescriptor<Descriptor>: GetRegisterParameter,
    BaselineAssembler: Move<Args1>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Handle_2<Name>, args: Args1, args_2: TaggedTaggedIndex) {
        ArgumentSettingHelper::<Descriptor, ARG_INDEX, Handle_2<Name>, Args1, TaggedTaggedIndex>::set_name::<N, M>(
            masm, arg, args, args_2,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper0<Descriptor> {
    pub _empty: u8,
    pub _of: PhantomData<Descriptor>,
}

impl<Descriptor: Copy> ArgumentSettingHelper0<Descriptor> {
    #[inline]
    pub unsafe fn set<const N: i32>(masm: Ptr<BaselineAssembler>, list: RegisterList)
    where
        StaticCallInterfaceDescriptor<Descriptor>: GetParameterCount,
    {
        // DCHECK_EQ(ArgIndex + list.register_count(), Descriptor::get_register_parameter_count());
        let mut i: i32 = 0;
        while i < StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter_count::<
            5,
            FirstInvalidRegisterHelper<5, 1>,
            FirstInvalidRegisterHelper<5, 2>,
            2,
            FirstInvalidRegisterHelper<5, 3>,
            3,
            FirstInvalidRegisterHelper<5, 4>,
            4,
            FirstInvalidRegisterHelper_2<5>,
            5,
            (),
            0,
            StaticCallInterfaceDescriptor<Descriptor>,
            N,
        >() {
            let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(i);
            masm.move_operand(target, BaselineAssembler::register_frame_operand(list.index(i as usize)));
            i = i.wrapping_add(1);
        }
    }
}

impl<Descriptor: Copy, const N: i32> Set<RegisterList, N> for ArgumentSettingHelper0<Descriptor>
where
    StaticCallInterfaceDescriptor<Descriptor>: GetParameterCount,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, list: RegisterList) {
        ArgumentSettingHelper0::<Descriptor>::set::<N>(masm, list)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelperNoIsRegister<Descriptor, const ARG_INDEX: i32, Args0, Args1> {
    pub _empty: u8,
    pub _of: PhantomData<(Descriptor, Args0, Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelperRegister<Descriptor, const ARG_INDEX: i32, Args0> {
    pub _empty: u8,
    pub _of: PhantomData<(Descriptor, Args0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_3<Descriptor, const ARG_INDEX: i32, Args0> {
    pub _empty: u8,
    pub _of: PhantomData<(Descriptor, Args0)>,
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy, Args1: Copy>
    ArgumentSettingHelperNoIsRegister<Descriptor, ARG_INDEX, Args0, Args1>
{
    #[inline]
    pub unsafe fn set<const N: i32, T: Copy>(masm: Ptr<BaselineAssembler>, arg: Args0, args: Args1)
    where
        PushHelper<Args0>: Push<Args0>,
        T: Push<Args1> + PushReverse<Args1>,
        Ptr<MacroAssembler>: PushSingle<Args0>,
    {
        if matches!(StackArgumentOrder::from_raw(N), StackArgumentOrder::DEFAULT) {
            masm.push_3::<_, _, T>(arg, args);
        } else {
            masm.push_reverse_2::<_, _, T>(arg, args);
        }
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy> ArgumentSettingHelperRegister<Descriptor, ARG_INDEX, Args0> {
    #[inline]
    pub unsafe fn set<const N: i32>(masm: Ptr<BaselineAssembler>, arg: Args0, args: Register, args_2: Register)
    where
        PushHelper<Args0>: Push<Args0>,
        Ptr<MacroAssembler>: PushSingle<Args0>,
    {
        if matches!(StackArgumentOrder::from_raw(N), StackArgumentOrder::DEFAULT) {
            masm.push_register(arg, args, args_2);
        } else {
            masm.push_reverse_register(arg, args, args_2);
        }
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy> ArgumentSettingHelper_3<Descriptor, ARG_INDEX, Args0> {
    #[inline]
    pub unsafe fn set<const N: i32, T: Copy>(masm: Ptr<BaselineAssembler>, arg: Args0)
    where
        T: Push<Args0> + PushReverse<Args0>,
    {
        if matches!(StackArgumentOrder::from_raw(N), StackArgumentOrder::DEFAULT) {
            masm.push::<_, T>(arg);
        } else {
            masm.push_reverse::<_, T>(arg);
        }
    }
}

impl<T: Copy, U: Copy, const N: i32, const M: i32, V: Copy> SetI32<RootIndex, T, M, V>
    for ArgumentSettingHelperNoIsRegister<U, N, RootIndex, T>
where
    V: Push<T> + PushReverse<T>,
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: RootIndex, args: T) {
        ArgumentSettingHelperNoIsRegister::<U, N, RootIndex, T>::set::<M, V>(masm, arg, args)
    }
}

impl<T: Copy, const N: i32, const M: i32> SetI32<Register, Register, M, ()>
    for ArgumentSettingHelperNoIsRegister<T, N, Register, Register>
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Register, args: Register) {
        ArgumentSettingHelperNoIsRegister::<T, N, Register, Register>::set::<M, PushHelper<Register>>(masm, arg, args)
    }
}

impl<T: Copy, const N: i32, const M: i32> SetWith2Args<RootIndex, Register, Register, M, 0, (), ()>
    for ArgumentSettingHelperRegister<T, N, RootIndex>
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: RootIndex, args: Register, args_2: Register) {
        ArgumentSettingHelperRegister::<T, N, RootIndex>::set::<M>(masm, arg, args, args_2)
    }
}

impl<T: Copy, const N: i32, const M: i32> SetWith2Args<Register, Register, Register, M, 0, (), ()>
    for ArgumentSettingHelperRegister<T, N, Register>
{
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Register, args: Register, args_2: Register) {
        ArgumentSettingHelperRegister::<T, N, Register>::set::<M>(masm, arg, args, args_2)
    }
}

impl<T: Copy, const N: i32, const M: i32> Set<RootIndex, M> for ArgumentSettingHelper_3<T, N, RootIndex> {
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: RootIndex) {
        ArgumentSettingHelper_3::<T, N, RootIndex>::set::<M, PushHelper<RootIndex>>(masm, arg)
    }
}

impl<T: Copy, const N: i32, const M: i32> Set<Register, M> for ArgumentSettingHelper_3<T, N, Register> {
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: Register) {
        ArgumentSettingHelper_3::<T, N, Register>::set::<M, PushHelper<Register>>(masm, arg)
    }
}

impl<T: Copy, const N: i32, const M: i32> Set<RegisterList, M> for ArgumentSettingHelper_3<T, N, RegisterList> {
    #[inline(always)]
    unsafe fn set(masm: Ptr<BaselineAssembler>, arg: RegisterList) {
        ArgumentSettingHelper_3::<T, N, RegisterList>::set::<M, PushHelperRegisterList>(masm, arg)
    }
}

rt::forward!(ArgumentSettingHelper_3<ForInNextDescriptor, 5, Operand> as Set<Operand, 0>: set(masm: Ptr<BaselineAssembler>, arg: Operand) = Self::set::<{ STACK_ARGUMENT_ORDER as i32 }, PushHelper<Operand>>);

pub trait SetWith5Args<Args0, Args1, Args2, Args3, Args4, Args5, const N: i32, const M: i32, T, U, V>: Sized {
    unsafe fn set(
        masm: Ptr<BaselineAssembler>,
        arg: Args0,
        args: Args1,
        args_2: Args2,
        args_3: Args3,
        args_4: Args4,
        args_5: Args5,
    );
}

pub unsafe fn move_arguments_for_builtin_with_3_args<
    Args0: Copy,
    Args1: Copy,
    Args2: Copy,
    T: Copy,
    const N: i32,
    U: Copy,
    const M: bool,
>(
    masm: Ptr<BaselineAssembler>,
    args: Args0,
    args_2: Args1,
    args_3: Args2,
) where
    ArgumentSettingHelper<T, 0, Args0, Args1, Args2>: SetWith2Args<Args0, Args1, Args2, 1, N, U, ()>,
{
    check_args(masm, args, args_2, args_3);
    <ArgumentSettingHelper<T, 0, Args0, Args1, Args2> as SetWith2Args<Args0, Args1, Args2, 1, N, U, ()>>::set(
        masm, args, args_2, args_3,
    );
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<M>() {
        masm.load_context(CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_with_arg<Args0: Copy, T: Copy, const N: i32, U: Copy, const M: bool>(
    masm: Ptr<BaselineAssembler>,
    args: Args0,
) where
    T: Set<Args0, N>,
{
    check_args_4(masm, args);
    <T as Set<Args0, N>>::set(masm, args);
    if StaticCallInterfaceDescriptor::<U>::has_context_parameter::<M>() {
        masm.load_context(CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_with_2_args<
    Args0: Copy,
    Args1: Copy,
    T: Copy,
    const N: i32,
    U: Copy,
    const M: bool,
>(
    masm: Ptr<BaselineAssembler>,
    args: Args0,
    args_2: Args1,
) where
    ArgumentSettingHelperIsRegister_2<T, 0, Args0, Args1>: SetI32<Args0, Args1, N, U>,
{
    check_args_baseline_assembler_2(masm, args, args_2);
    <ArgumentSettingHelperIsRegister_2<T, 0, Args0, Args1> as SetI32<Args0, Args1, N, U>>::set(masm, args, args_2);
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<M>() {
        masm.load_context(CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_with_6_args<
    Args0: Copy,
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    Args4: Copy,
    Args5: Copy,
    T: Copy,
    const N: i32,
    const M: i32,
    U: Copy,
    V: Copy,
    W: Copy,
    const K: bool,
>(
    masm: Ptr<BaselineAssembler>,
    args: Args0,
    args_2: Args1,
    args_3: Args2,
    args_4: Args3,
    args_5: Args4,
    args_6: Args5,
) where
    ArgumentSettingHelperIsRegister_4<T, 0, Args0, Args1, Args2, Args3, Args4, Args5>:
        SetWith5Args<Args0, Args1, Args2, Args3, Args4, Args5, N, M, U, V, W>,
{
    check_args_3(masm, args, args_2, args_3, args_4, args_5, args_6);
    <ArgumentSettingHelperIsRegister_4<T, 0, Args0, Args1, Args2, Args3, Args4, Args5> as SetWith5Args<
        Args0,
        Args1,
        Args2,
        Args3,
        Args4,
        Args5,
        N,
        M,
        U,
        V,
        W,
    >>::set(masm, args, args_2, args_3, args_4, args_5, args_6);
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<K>() {
        masm.load_context(CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_2<
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    Args4: Copy,
    T: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
    U: Copy,
    V: Copy,
    W: Copy,
    const L: bool,
>(
    masm: Ptr<BaselineAssembler>,
    args: Register,
    args_2: Args1,
    args_3: Args2,
    args_4: Args3,
    args_5: Args4,
) where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
    ArgumentSettingHelperIsRegister<T, 1, Args1, Args2, Args3, Args4>:
        SetWith3Args<Args1, Args2, Args3, Args4, N, M, K, U, V, W>,
{
    check_args_register(masm, args, args_2, args_3, args_4, args_5);
    ArgumentSettingHelperIsRegister_3::<T, 0, Register, Args1, Args2, Args3, Args4>::set::<1, N, M, K, U, V, W>(
        masm, args, args_2, args_3, args_4, args_5,
    );
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<L>() {
        masm.load_context(CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_with_4_args<
    Args0: Copy,
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    T: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
    U: Copy,
    V: Copy,
    const L: bool,
>(
    masm: Ptr<BaselineAssembler>,
    args: Args0,
    args_2: Args1,
    args_3: Args2,
    args_4: Args3,
) where
    ArgumentSettingHelperIsRegister<T, 0, Args0, Args1, Args2, Args3>:
        SetWith3Args<Args0, Args1, Args2, Args3, N, M, K, U, V, ()>,
{
    check_args_baseline_assembler(masm, args, args_2, args_3, args_4);
    <ArgumentSettingHelperIsRegister<T, 0, Args0, Args1, Args2, Args3> as SetWith3Args<
        Args0,
        Args1,
        Args2,
        Args3,
        N,
        M,
        K,
        U,
        V,
        (),
    >>::set(masm, args, args_2, args_3, args_4);
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<L>() {
        masm.load_context(CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_register(
    masm: Ptr<BaselineAssembler>,
    args: Register,
    args_2: register_x64::Register,
    args_3: u32,
    args_4: Register,
    args_5: TaggedTaggedIndex,
    args_6: RootIndex,
    args_7: RegisterList,
) {
    check_args_u32(masm, args, args_2, args_3, args_4, args_5, args_6, args_7);
    ArgumentSettingHelperConstructWithSpreadBaselineDescriptor0::set(
        masm, args, args_2, args_3, args_4, args_5, args_6, args_7,
    );
    if StaticCallInterfaceDescriptor::<ConstructWithSpreadBaselineDescriptor>::has_context_parameter::<
        { ConstructWithSpreadBaselineDescriptor::NO_CONTEXT },
    >() {
        masm.load_context(CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin<T: Copy, const N: bool>(masm: Ptr<BaselineAssembler>) {
    check_args_2(masm);
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<N>() {
        masm.load_context(CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn baseline_assembler_options(isolate: Ptr<Isolate>) -> AssemblerOptions {
    let mut options = AssemblerOptions::default(isolate);
    options.builtin_call_jump_mode = if isolate.is_short_builtin_calls_enabled() {
        BuiltinCallJumpMode::PCRelative
    } else {
        FALLBACK_BUILTIN_CALL_JUMP_MODE_FOR_BASELINE
    };
    options
}

pub const AVERAGE_BYTECODE_TO_INSTRUCTION_RATIO: i32 = 7;

pub unsafe fn allocate_buffer(
    bytecodes: DirectHandle<BytecodeArray>,
) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
    let mut estimated_size = CheckedNumeric::<i32>::new();
    estimated_size = BaselineCompiler::estimate_instruction_size(bytecodes.deref());
    let mut raw_estimated_size: i32 = 0;
    if !estimated_size.assign_if_valid::<{ IntegerRepresentation::Signed as i32 }>(raw_estimated_size.p())
        || raw_estimated_size > AssemblerBase::MAXIMAL_BUFFER_SIZE
    {
        V8::fatal_process_out_of_memory(Ptr::null(), c"BaselineCompiler::AllocateBuffer".p(), NO_OOM_DETAILS.p());
    }
    let rounded_size = round_up_value_i32(raw_estimated_size, (4 * KB) as isize);
    if rounded_size > AssemblerBase::MAXIMAL_BUFFER_SIZE {
        V8::fatal_process_out_of_memory(Ptr::null(), c"BaselineCompiler::AllocateBuffer".p(), NO_OOM_DETAILS.p());
    }
    new_assembler_buffer(rounded_size)
}

impl BaselineCompiler {
    pub unsafe fn construct(
        &self,
        local_isolate: Ptr<LocalIsolate>,
        shared_function_info: Handle_2<SharedFunctionInfo>,
        bytecode: Handle_2<BytecodeArray>,
    ) {
        self.m().local_isolate = local_isolate;
        self.m().stats = local_isolate.runtime_call_stats();
        self.m().shared_function_info = shared_function_info;
        self.m().interpreter_data = Handle_2::<HeapObject>::new();
        self.m().bytecode = bytecode;
        self.zone.construct(local_isolate.allocator(), c"BaselineCompiler".p());
        self.masm.construct_zone_assembler_options(
            local_isolate.get_main_thread_isolate_unsafe(),
            variant_3::from_0::<_, Ptr<Zone>>(self.zone.p()),
            baseline_assembler_options(local_isolate.get_main_thread_isolate_unsafe()),
            CodeObjectRequired::new(false),
            allocate_buffer(DirectHandle::from_handle(bytecode)),
        );
        self.m().basm = BaselineAssembler::new(self.masm.p());
        self.iterator.construct(self.bytecode, 0);
        self.m().bytecode_offset_table_builder = BytecodeOffsetTableBuilder::new();
        self.m().allow_sparkplug_plus =
            V8_FLAGS.sparkplug_plus.to_value() && local_isolate.is_short_builtin_calls_enabled();
        self.m().labels = self.zone.allocate_array::<Label>(self.bytecode.length() as usize);
        self.label_tags.construct_with_length(2i32.wrapping_mul(self.bytecode.length()), self.zone.p());
        // Empirically determined expected size of the offset table at the 95th %ile,
        // based on the size of the bytecode, to be:
        //
        //   16 + (bytecode size) / 4
        self.bytecode_offset_table_builder.reserve(bit_ceil((16 + self.bytecode.size() / 4) as usize));
    }

    pub unsafe fn generate_code(&self) {
        {
            // Mark exception handlers as valid indirect jump targets. This is required
            // when CFI is enabled, to allow indirect jumps into baseline code.
            rt::local!(table = HandlerTable::construct_from_bytecode_array(self.bytecode.deref()));
            let mut i: u32 = 0;
            while i < table.number_of_range_entries() {
                self.mark_indirect_jump_target(table.get_range_handler(i));
                i += 1;
            }
            while !self.iterator.done() {
                self.pre_visit_single_bytecode();
                self.iterator.advance();
            }
            self.iterator.reset();
        }
        // No code generated yet.
        rt::dcheck!(self.basm.pc_offset() == 0);
        self.basm.code_entry();
        self.prologue();
        self.add_position();
        while !self.iterator.done() {
            self.visit_single_bytecode();
            self.add_position();
            self.iterator.advance();
        }
    }

    pub unsafe fn build(&self) -> MaybeHandle<Code> {
        let mut desc = CodeDesc::new();
        self.basm.get_code(self.local_isolate, desc.p());
        // Allocate the bytecode offset table.
        let bytecode_offset_table = self.bytecode_offset_table_builder.to_bytecode_offset_table(self.local_isolate);
        rt::local!(
            code_builder = CodeBuilder::construct_with_local_isolate(self.local_isolate, desc.p(), CodeKind::BASELINE)
        );
        code_builder.set_bytecode_offset_table(bytecode_offset_table);
        if self.shared_function_info.has_interpreter_data(IsolateForSandbox::from_local_isolate(self.local_isolate)) {
            // The SFI lives inside the sandbox and may have been mutated between the
            // main-thread snapshot of |bytecode| and this background-thread re-read.
            // Refuse to bake a foreign InterpreterData (whose bytecode_array() does
            // not match the snapshot) into the trusted Code object.
            let interpreter_data = Handle_2::with_object_local_isolate(
                self.shared_function_info.interpreter_data(IsolateForSandbox::from_local_isolate(self.local_isolate)),
                self.local_isolate,
            );
            let _cmp = cmp_eq_impl_5(interpreter_data.bytecode_array(), self.bytecode.deref());
            rt::check!(_cmp, v8_fatal, c"interpreter_data->bytecode_array() == *bytecode_");
            code_builder.set_interpreter_data(Handle::from_handle(interpreter_data));
        } else {
            code_builder.set_interpreter_data(Handle::from_handle(self.bytecode));
        }
        code_builder.set_parameter_count(self.bytecode.parameter_count());
        code_builder.try_build()
    }

    pub unsafe fn estimate_instruction_size(bytecode: Tagged<BytecodeArray>) -> CheckedNumeric<i32> {
        mul(CheckedNumeric::from_value(bytecode.length()), AVERAGE_BYTECODE_TO_INSTRUCTION_RATIO)
    }

    /// Register operands.
    pub unsafe fn register_operand(&self, operand_index: i32) -> Register {
        self.iterator().get_register_operand(operand_index)
    }

    pub unsafe fn load_register(&self, output: register_x64::Register, operand_index: i32) {
        self.basm.load_register(output, self.register_operand(operand_index));
    }

    pub unsafe fn store_register(&self, operand_index: i32, value: register_x64::Register) {
        self.basm.move__3(self.register_operand(operand_index), value);
    }

    pub unsafe fn store_register_pair(
        &self,
        operand_index: i32,
        val0: register_x64::Register,
        val1: register_x64::Register,
    ) {
        let pair { first: reg0, second: reg1 } = self.iterator().get_register_pair_operand(operand_index);
        self.basm.store_register(reg0, val0);
        self.basm.store_register(reg1, val1);
    }

    /// Constant pool operands.
    pub unsafe fn constant<Type: Copy>(&self, operand_index: i32) -> Handle_2<Type> {
        cast::<Type, Object, _, _>(
            self.iterator().get_constant_for_operand_local_isolate(operand_index, self.local_isolate),
        )
    }

    /// Call helpers.
    pub unsafe fn call_builtin_with_3_args<
        const BUILTIN: i32,
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        T: Copy,
        const N: i32,
        U: Copy,
        const M: bool,
    >(
        &self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
    ) where
        ArgumentSettingHelper<T, 0, Args0, Args1, Args2>: SetWith2Args<Args0, Args1, Args2, 1, N, U, ()>,
    {
        move_arguments_for_builtin_with_3_args::<_, _, _, T, N, U, M>(self.basm.p(), args, args_2, args_3);
        self.basm.call_builtin(BUILTIN);
    }

    pub unsafe fn call_builtin_with_arg<
        const BUILTIN: i32,
        Args0: Copy,
        T: Copy,
        const N: i32,
        U: Copy,
        const M: bool,
    >(
        &self,
        args: Args0,
    ) where
        T: Set<Args0, N>,
    {
        move_arguments_for_builtin_with_arg::<_, T, N, U, M>(self.basm.p(), args);
        self.basm.call_builtin(BUILTIN);
    }

    pub unsafe fn call_builtin_with_2_args<
        const BUILTIN: i32,
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        const N: i32,
        U: Copy,
        const M: bool,
    >(
        &self,
        args: Args0,
        args_2: Args1,
    ) where
        ArgumentSettingHelperIsRegister_2<T, 0, Args0, Args1>: SetI32<Args0, Args1, N, U>,
    {
        move_arguments_for_builtin_with_2_args::<_, _, T, N, U, M>(self.basm.p(), args, args_2);
        self.basm.call_builtin(BUILTIN);
    }

    pub unsafe fn call_builtin_with_6_args<
        const BUILTIN: i32,
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        Args3: Copy,
        Args4: Copy,
        Args5: Copy,
        T: Copy,
        const N: i32,
        const M: i32,
        U: Copy,
        V: Copy,
        W: Copy,
        const K: bool,
    >(
        &self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
    ) where
        ArgumentSettingHelperIsRegister_4<T, 0, Args0, Args1, Args2, Args3, Args4, Args5>:
            SetWith5Args<Args0, Args1, Args2, Args3, Args4, Args5, N, M, U, V, W>,
    {
        move_arguments_for_builtin_with_6_args::<_, _, _, _, _, _, T, N, M, U, V, W, K>(
            self.basm.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        self.basm.call_builtin(BUILTIN);
    }

    pub unsafe fn call_builtin_2<
        const BUILTIN: i32,
        Args1: Copy,
        Args2: Copy,
        Args3: Copy,
        Args4: Copy,
        T: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        U: Copy,
        V: Copy,
        W: Copy,
        const L: bool,
    >(
        &self,
        args: Register,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
    ) where
        StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
        ArgumentSettingHelperIsRegister<T, 1, Args1, Args2, Args3, Args4>:
            SetWith3Args<Args1, Args2, Args3, Args4, N, M, K, U, V, W>,
    {
        move_arguments_for_builtin_2::<_, _, _, _, T, N, M, K, U, V, W, L>(
            self.basm.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        self.basm.call_builtin(BUILTIN);
    }

    pub unsafe fn call_builtin_with_4_args<
        const BUILTIN: i32,
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        Args3: Copy,
        T: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        U: Copy,
        V: Copy,
        const L: bool,
    >(
        &self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
    ) where
        ArgumentSettingHelperIsRegister<T, 0, Args0, Args1, Args2, Args3>:
            SetWith3Args<Args0, Args1, Args2, Args3, N, M, K, U, V, ()>,
    {
        move_arguments_for_builtin_with_4_args::<_, _, _, _, T, N, M, K, U, V, L>(
            self.basm.p(),
            args,
            args_2,
            args_3,
            args_4,
        );
        self.basm.call_builtin(BUILTIN);
    }

    pub unsafe fn call_builtin<const BUILTIN: i32, T: Copy, const N: bool>(&self) {
        move_arguments_for_builtin::<T, N>(self.basm.p());
        self.basm.call_builtin(BUILTIN);
    }

    pub unsafe fn call_runtime_3<Args0: Copy, Args1: Copy>(&self, function: FunctionId, args: Args0, args_2: Args1)
    where
        PushHelper<Args0>: Push<Args0>,
        PushHelper<Args1>: Push<Args1>,
    {
        self.basm.load_context(CONTEXT_REGISTER);
        let nargs = self.basm.push_3::<_, _, PushHelper<Args1>>(args, args_2);
        self.basm.call_runtime(function, nargs);
    }

    pub unsafe fn call_runtime<Args0: Copy, T: Copy>(&self, function: FunctionId, args: Args0)
    where
        T: Push<Args0>,
    {
        self.basm.load_context(CONTEXT_REGISTER);
        let nargs = self.basm.push::<_, T>(args);
        self.basm.call_runtime(function, nargs);
    }

    pub unsafe fn build_exponentiate<const GENERIC_BUILTIN: i32, LhsArg: Copy, RhsArg: Copy>(
        &self,
        lhs: LhsArg,
        rhs: RhsArg,
    ) where
        ArgumentSettingHelper<BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 0, LhsArg, RhsArg, i32>:
            SetWith2Args<LhsArg, RhsArg, i32, 1, 2, (), ()>,
    {
        let feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        if self.allow_sparkplug_plus {
            match BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
                self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
            )) {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::Exponentiate_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(lhs, rhs, feedback_index_offset);
                    return;
                }
                BinaryOperationFeedbackType::SignedSmall | BinaryOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::Exponentiate_Number_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(lhs, rhs, feedback_index_offset);
                    return;
                }
                _ => {}
            }
        }
        self.call_builtin_with_3_args::<GENERIC_BUILTIN, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(lhs, rhs, feedback_index_offset);
    }

    /// Emits an inlined Smi Add/Sub/And/Or/Xor/ShiftRight followed by a slow-path
    /// call to |kSmiBuiltin|.
    pub unsafe fn try_emit_inline_smi_binary_operation_2<
        const OPERATION: u8,
        const SMI_BUILTIN: i32,
        const GENERIC_BUILTIN: i32,
    >(
        &self,
        feedback_type: BinaryOperationFeedbackType,
        feedback_index_offset: i32,
        lhs: register_x64::Register,
        rhs: TaggedSmi,
    ) -> bool {
        if !V8_FLAGS.sparkplug_inline_smi.to_value()
            || !matches!(feedback_type, BinaryOperationFeedbackType::SignedSmall)
        {
            return false;
        }
        // DCHECK_EQ(lhs, INTERPRETER_ACCUMULATOR_REGISTER);
        let mut slow = Label::new();
        let mut done = Label::new();
        self.basm.jump_if_not_smi(lhs, slow.p(), LabelDistance::Near);
        self.basm.smi_add_sub_and_jump_if_overflow(
            INTERPRETER_ACCUMULATOR_REGISTER,
            lhs,
            rhs,
            Operation::from_raw(OPERATION),
            slow.p(),
            LabelDistance::Near,
        );
        self.basm.jump(done.p(), LabelDistance::Near);
        self.basm.bind(slow.p());
        if self.allow_sparkplug_plus {
            self.call_builtin_with_3_args::<SMI_BUILTIN, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(lhs, rhs, feedback_index_offset);
        } else {
            self.call_builtin_with_3_args::<GENERIC_BUILTIN, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(lhs, rhs, feedback_index_offset);
        }
        self.basm.bind(done.p());
        true
    }

    pub unsafe fn try_emit_inline_smi_binary_operation<
        const OPERATION: u8,
        const SMI_BUILTIN: i32,
        const GENERIC_BUILTIN: i32,
    >(
        &self,
        feedback_type: BinaryOperationFeedbackType,
        feedback_index_offset: i32,
        lhs: register_x64::Register,
        rhs: TaggedSmi,
    ) -> bool {
        if !V8_FLAGS.sparkplug_inline_smi.to_value()
            || !matches!(feedback_type, BinaryOperationFeedbackType::SignedSmall)
        {
            return false;
        }
        // DCHECK_EQ(lhs, INTERPRETER_ACCUMULATOR_REGISTER);
        let mut slow = Label::new();
        let mut done = Label::new();
        self.basm.jump_if_not_smi(lhs, slow.p(), LabelDistance::Near);
        self.basm.smi_bitwise_op(lhs, rhs, Operation::from_raw(OPERATION));
        self.basm.jump(done.p(), LabelDistance::Near);
        self.basm.bind(slow.p());
        if self.allow_sparkplug_plus {
            self.call_builtin_with_3_args::<SMI_BUILTIN, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(lhs, rhs, feedback_index_offset);
        } else {
            self.call_builtin_with_3_args::<GENERIC_BUILTIN, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(lhs, rhs, feedback_index_offset);
        }
        self.basm.bind(done.p());
        true
    }

    /// Emits an inlined Smi Inc/Dec for |Operation|, followed by a slow-path
    /// call to |kSmiBuiltin|. Returns false without emitting anything when
    /// inlining is disabled or when the compile-time embedded feedback hint is not
    /// exactly SignedSmall.
    pub unsafe fn try_emit_inline_smi_unary<const OPERATION: u8, const SMI_BUILTIN: i32, const GENERIC_BUILTIN: i32>(
        &self,
        feedback_type: BinaryOperationFeedbackType,
        feedback_index_offset: i32,
    ) -> bool {
        if !V8_FLAGS.sparkplug_inline_smi.to_value() {
            return false;
        }
        if !matches!(feedback_type, BinaryOperationFeedbackType::SignedSmall) {
            return false;
        }
        let delta: i32 = if OPERATION as u8 == Operation::Increment as u8 { 1 } else { -1 };
        let mut slow = Label::new();
        let mut done = Label::new();
        self.basm.jump_if_not_smi(INTERPRETER_ACCUMULATOR_REGISTER, slow.p(), LabelDistance::Near);
        // Smi overflow bails out so that the stub records kNumber for the patcher.
        self.basm.smi_add_constant_and_jump_if_overflow(
            INTERPRETER_ACCUMULATOR_REGISTER,
            delta,
            slow.p(),
            LabelDistance::Near,
        );
        self.basm.jump(done.p(), LabelDistance::Far);
        self.basm.bind(slow.p());
        if self.allow_sparkplug_plus {
            self.call_builtin_with_2_args::<SMI_BUILTIN, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        } else {
            self.call_builtin_with_2_args::<GENERIC_BUILTIN, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
        self.basm.bind(done.p());
        true
    }

    pub unsafe fn build_call<Args0: Copy, const N: i32, const M: i32>(&self, slot: u32, arg_count: u32, args: Args0)
    where
        ArgumentSettingHelper_3<CallTrampolineBaselineCompactDescriptor, 2, Args0>:
            Set<Args0, { CallTrampolineBaselineCompactDescriptor::STACK_ARGUMENT_ORDER as i32 }>,
        ArgumentSettingHelper_3<CallTrampolineBaselineDescriptor, 3, Args0>:
            Set<Args0, { CallTrampolineBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 }>,
    {
        let mut bitfield: u32 = 0;
        if CallTrampolineBaselineCompactDescriptor::encode_bit_field(arg_count, slot as usize, bitfield.p()) {
            self.call_builtin_with_3_args::<N, _, _, _, CallTrampolineBaselineCompactDescriptor, { CallTrampolineBaselineCompactDescriptor::STACK_ARGUMENT_ORDER as i32 }, ArgumentSettingHelper_3<CallTrampolineBaselineCompactDescriptor, 2, Args0>, { CallTrampolineBaselineCompactDescriptor::NO_CONTEXT }>(/* kFunction */ self.register_operand(0), /* ActualArgumentsCount | kSlot */ bitfield, args); // Arguments
        } else {
            self.call_builtin_with_4_args::<M, _, _, _, _, CallTrampolineBaselineDescriptor, 1, { CallTrampolineBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 }, 0, ArgumentSettingHelperIsRegister_2<CallTrampolineBaselineDescriptor, 2, u32, Args0>, ArgumentSettingHelper_3<CallTrampolineBaselineDescriptor, 3, Args0>, { CallTrampolineBaselineDescriptor::NO_CONTEXT }>(/* kFunction */ self.register_operand(0), /* ActualArgumentsCount */ arg_count, /* kSlot */ slot, args); // Arguments
        }
    }

    pub unsafe fn build_call_register<Args0: Copy, const N: i32, const M: i32>(
        &self,
        slot: u32,
        arg_count: u32,
        args: Args0,
        args_2: Register,
        args_3: Register,
    ) where
        ArgumentSettingHelperRegister<CallTrampolineBaselineCompactDescriptor, 2, Args0>: SetWith2Args<
                Args0,
                Register,
                Register,
                { CallTrampolineBaselineCompactDescriptor::STACK_ARGUMENT_ORDER as i32 },
                0,
                (),
                (),
            >,
        ArgumentSettingHelperRegister<CallTrampolineBaselineDescriptor, 3, Args0>: SetWith2Args<
                Args0,
                Register,
                Register,
                { CallTrampolineBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 },
                0,
                (),
                (),
            >,
    {
        let mut bitfield: u32 = 0;
        if CallTrampolineBaselineCompactDescriptor::encode_bit_field(arg_count, slot as usize, bitfield.p()) {
            self.call_builtin_2::<N, _, _, _, _, CallTrampolineBaselineCompactDescriptor, { CallTrampolineBaselineCompactDescriptor::STACK_ARGUMENT_ORDER as i32 }, 0, _, ArgumentSettingHelperRegister<CallTrampolineBaselineCompactDescriptor, 2, Args0>, (), (), { CallTrampolineBaselineCompactDescriptor::NO_CONTEXT }>(/* kFunction */ self.register_operand(0), /* ActualArgumentsCount | kSlot */ bitfield, args, args_2, args_3); // Arguments
        } else {
            self.call_builtin_with_6_args::<M, _, _, _, _, _, _, CallTrampolineBaselineDescriptor, 2, { CallTrampolineBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 }, ArgumentSettingHelperRegister<CallTrampolineBaselineDescriptor, 3, Args0>, (), (), { CallTrampolineBaselineDescriptor::NO_CONTEXT }>(/* kFunction */ self.register_operand(0), /* ActualArgumentsCount */ arg_count, /* kSlot */ slot, args, args_2, args_3); // Arguments
        }
    }

    pub unsafe fn build_call_2<Args0: Copy, Args1: Copy, T: Copy, const N: i32, const M: i32>(
        &self,
        slot: u32,
        arg_count: u32,
        args: Args0,
        args_2: Args1,
    ) where
        ArgumentSettingHelperNoIsRegister<CallTrampolineBaselineCompactDescriptor, 2, Args0, Args1>:
            SetI32<Args0, Args1, { CallTrampolineBaselineCompactDescriptor::STACK_ARGUMENT_ORDER as i32 }, T>,
        ArgumentSettingHelperNoIsRegister<CallTrampolineBaselineDescriptor, 3, Args0, Args1>:
            SetI32<Args0, Args1, { CallTrampolineBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 }, T>,
    {
        let mut bitfield: u32 = 0;
        if CallTrampolineBaselineCompactDescriptor::encode_bit_field(arg_count, slot as usize, bitfield.p()) {
            self.call_builtin_with_4_args::<N, _, _, _, _, CallTrampolineBaselineCompactDescriptor, 1, { CallTrampolineBaselineCompactDescriptor::STACK_ARGUMENT_ORDER as i32 }, 0, ArgumentSettingHelperNoIsRegister<CallTrampolineBaselineCompactDescriptor, 2, Args0, Args1>, T, { CallTrampolineBaselineCompactDescriptor::NO_CONTEXT }>(/* kFunction */ self.register_operand(0), /* ActualArgumentsCount | kSlot */ bitfield, args, args_2); // Arguments
        } else {
            self.call_builtin_2::<M, _, _, _, _, CallTrampolineBaselineDescriptor, { CallTrampolineBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 }, 0, _, ArgumentSettingHelper<CallTrampolineBaselineDescriptor, 2, u32, Args0, Args1>, ArgumentSettingHelperNoIsRegister<CallTrampolineBaselineDescriptor, 3, Args0, Args1>, T, { CallTrampolineBaselineDescriptor::NO_CONTEXT }>(/* kFunction */ self.register_operand(0), /* ActualArgumentsCount */ arg_count, /* kSlot */ slot, args, args_2); // Arguments
        }
    }

    /// Emits an inlined Smi compare for |Operation|, followed by a slow-path
    /// call to |kSmiBuiltin|. Returns false without emitting anything when
    /// inlining is disabled or when the compile-time embedded feedback hint is not
    /// exactly SignedSmall.
    pub unsafe fn try_emit_inline_smi_compare_2<
        const OPERATION: u8,
        const SMI_BUILTIN: i32,
        const GENERIC_BUILTIN: i32,
    >(
        &self,
        feedback_type: CompareOperationFeedbackType,
        feedback_index_offset: i32,
    ) -> bool
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>: ConstructGetKeywordValuesFromLocaleClosure<
            TryEmitInlineSmiCompareClosure_2<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>,
        >,
    {
        if !V8_FLAGS.sparkplug_inline_smi.to_value() {
            return false;
        }
        if !matches!(feedback_type, CompareOperationFeedbackType::SignedSmall) {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let candidate = self.get_compare_branch_candidate();
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let mut lhs = scratch_scope.acquire_scratch();
        self.basm.move_(lhs, self.register_operand(0));
        // Equal Smis have identical tagged values, so check lhs first and let a
        // tagged-equal hit return true without checking rhs. Only the not-equal
        // edge needs to verify rhs before returning false.
        self.basm.jump_if_not_smi(lhs, slow.p(), LabelDistance::Near);
        let jump_if_true = TryEmitInlineSmiCompareClosure_2::<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN> {
            this_: self.p(),
            lhs: lhs.p(),
            slow: slow.p(),
        };
        if candidate.to_bool() {
            jump_if_true.call(if_true.p(), LabelDistance::Near);
            self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::FalseValue);
            self.basm.jump(
                self.ensure_label(candidate.arrow_mut().false_offset, StrongAlias::new(false)),
                LabelDistance::Far,
            );
            self.basm.bind(if_true.p());
            self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
            self.basm.jump(
                self.ensure_label(candidate.arrow_mut().true_offset, StrongAlias::new(false)),
                LabelDistance::Far,
            );
        } else {
            {
                rt::object!(
                    function_5<*const __policy_storage, *mut Label, u32>,
                    t = function_5::<*const __policy_storage, *mut Label, u32>::construct::<
                        TryEmitInlineSmiCompareClosure_2<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>,
                    >(jump_if_true)
                );
                self.select_boolean_constant(INTERPRETER_ACCUMULATOR_REGISTER, t);
            }
            self.basm.jump(done.p(), LabelDistance::Far);
        }
        self.basm.bind(slow.p());
        if self.allow_sparkplug_plus {
            self.call_builtin_with_3_args::<SMI_BUILTIN, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        } else {
            self.call_builtin_with_3_args::<GENERIC_BUILTIN, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
        self.basm.bind(done.p());
        true
    }

    pub unsafe fn try_emit_inline_smi_compare<const OPERATION: u8, const SMI_BUILTIN: i32, const GENERIC_BUILTIN: i32>(
        &self,
        feedback_type: CompareOperationFeedbackType,
        feedback_index_offset: i32,
    ) -> bool
    where
        TryEmitInlineSmiCompareClosure<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>: Call,
        __policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>: ConstructGetKeywordValuesFromLocaleClosure<
            TryEmitInlineSmiCompareClosure<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>,
        >,
    {
        if !V8_FLAGS.sparkplug_inline_smi.to_value() {
            return false;
        }
        if !matches!(feedback_type, CompareOperationFeedbackType::SignedSmall) {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let candidate = self.get_compare_branch_candidate();
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let mut lhs = scratch_scope.acquire_scratch();
        self.basm.move_(lhs, self.register_operand(0));
        self.basm.jump_if_not_both_smi(lhs, INTERPRETER_ACCUMULATOR_REGISTER, slow.p(), LabelDistance::Near);
        let jump_if_true =
            TryEmitInlineSmiCompareClosure::<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN> { this_: self.p(), lhs: lhs.p() };
        if candidate.to_bool() {
            <TryEmitInlineSmiCompareClosure<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN> as Call>::call(
                &jump_if_true,
                if_true.p(),
                LabelDistance::Near,
            );
            self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::FalseValue);
            self.basm.jump(
                self.ensure_label(candidate.arrow_mut().false_offset, StrongAlias::new(false)),
                LabelDistance::Far,
            );
            self.basm.bind(if_true.p());
            self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
            self.basm.jump(
                self.ensure_label(candidate.arrow_mut().true_offset, StrongAlias::new(false)),
                LabelDistance::Far,
            );
        } else {
            {
                rt::object!(
                    function_5<*const __policy_storage, *mut Label, u32>,
                    t = function_5::<*const __policy_storage, *mut Label, u32>::construct::<
                        TryEmitInlineSmiCompareClosure<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>,
                    >(jump_if_true)
                );
                self.select_boolean_constant(INTERPRETER_ACCUMULATOR_REGISTER, t);
            }
            self.basm.jump(done.p(), LabelDistance::Far);
        }
        self.basm.bind(slow.p());
        if self.allow_sparkplug_plus {
            self.call_builtin_with_3_args::<SMI_BUILTIN, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        } else {
            self.call_builtin_with_3_args::<GENERIC_BUILTIN, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
        self.basm.bind(done.p());
        true
    }

    pub unsafe fn constant_smi(&self, operand_index: i32) -> TaggedSmi {
        self.iterator().get_constant_at_index_as_smi(operand_index)
    }

    pub unsafe fn load_constant(&self, output: register_x64::Register, operand_index: i32) {
        self.basm.move_heap_object(output, self.constant::<HeapObject>(operand_index));
    }

    /// Immediate value operands.
    pub unsafe fn uint(&self, operand_index: i32) -> u32 {
        self.iterator().get_unsigned_immediate_operand(operand_index)
    }

    pub unsafe fn int(&self, operand_index: i32) -> i32 { self.iterator().get_immediate_operand(operand_index) }

    pub unsafe fn constant_pool_index(&self, operand_index: i32) -> u32 {
        self.iterator().get_constant_pool_index_operand(operand_index)
    }

    pub unsafe fn feedback_slot(&self, operand_index: i32) -> u32 {
        self.iterator().get_feedback_slot_operand(operand_index)
    }

    pub unsafe fn context_slot(&self, operand_index: i32) -> u32 {
        self.iterator().get_context_slot_operand(operand_index)
    }

    pub unsafe fn coverage_slot(&self, operand_index: i32) -> u32 {
        self.iterator().get_coverage_slot_operand(operand_index)
    }

    pub unsafe fn flag8(&self, operand_index: i32) -> u32 { self.iterator().get_flag8_operand(operand_index) }

    pub unsafe fn flag16(&self, operand_index: i32) -> u32 { self.iterator().get_flag16_operand(operand_index) }

    pub unsafe fn embedded_feedback(&self, operand_index: i32) -> u8 {
        self.iterator().get_embedded_feedback(operand_index)
    }

    pub unsafe fn register_count(&self, operand_index: i32) -> u32 {
        self.iterator().get_register_count_operand(operand_index)
    }

    pub unsafe fn constant_pool_index_as_tagged(&self, operand_index: i32) -> TaggedTaggedIndex {
        TaggedIndex::from_intptr(self.constant_pool_index(operand_index) as isize)
    }

    pub unsafe fn feedback_slot_as_tagged(&self, operand_index: i32) -> TaggedTaggedIndex {
        TaggedIndex::from_intptr(self.feedback_slot(operand_index) as isize)
    }

    pub unsafe fn context_slot_as_tagged(&self, operand_index: i32) -> TaggedTaggedIndex {
        TaggedIndex::from_intptr(self.context_slot(operand_index) as isize)
    }

    pub unsafe fn coverage_slot_as_tagged(&self, operand_index: i32) -> TaggedTaggedIndex {
        TaggedIndex::from_intptr(self.coverage_slot(operand_index) as isize)
    }

    pub unsafe fn uint_as_tagged(&self, operand_index: i32) -> TaggedTaggedIndex {
        TaggedIndex::from_intptr(self.uint(operand_index) as isize)
    }

    pub unsafe fn constant_pool_index_as_smi(&self, operand_index: i32) -> TaggedSmi {
        Smi::from_int(self.constant_pool_index(operand_index) as i32)
    }

    pub unsafe fn feedback_slot_as_smi(&self, operand_index: i32) -> TaggedSmi {
        Smi::from_int(self.feedback_slot(operand_index) as i32)
    }

    pub unsafe fn context_slot_as_smi(&self, operand_index: i32) -> TaggedSmi {
        Smi::from_int(self.context_slot(operand_index) as i32)
    }

    pub unsafe fn coverage_slot_as_smi(&self, operand_index: i32) -> TaggedSmi {
        Smi::from_int(self.coverage_slot(operand_index) as i32)
    }

    pub unsafe fn abort_reason_as_smi(&self, operand_index: i32) -> TaggedSmi {
        Smi::from_enum_abort_reason(self.iterator().get_abort_reason_operand(operand_index))
    }

    pub unsafe fn int_as_smi(&self, operand_index: i32) -> TaggedSmi { Smi::from_int(self.int(operand_index)) }

    pub unsafe fn uint_as_smi(&self, operand_index: i32) -> TaggedSmi { Smi::from_int(self.uint(operand_index) as i32) }

    pub unsafe fn flag8_as_smi(&self, operand_index: i32) -> TaggedSmi {
        Smi::from_int(self.flag8(operand_index) as i32)
    }

    pub unsafe fn flag16_as_smi(&self, operand_index: i32) -> TaggedSmi {
        Smi::from_int(self.flag16(operand_index) as i32)
    }

    /// Feedback vector.
    pub unsafe fn feedback_vector(&self) -> Operand { self.basm.feedback_vector_operand() }

    pub unsafe fn load_feedback_vector(&self, output: register_x64::Register) {
        self.basm.move_operand(output, self.basm.feedback_vector_operand());
    }

    pub unsafe fn load_closure_feedback_array(&self, output: register_x64::Register) {
        self.load_feedback_vector(output);
        self.basm.load_tagged_field(output, output, offset_of!(FeedbackVector, closure_feedback_cell_array) as i32);
    }

    // Misc. helpers.

    /// Select the root boolean constant based on the jump in the given
    /// `jump_func` -- the function should jump to the given label if we want to
    /// select "true", otherwise it should fall through.
    pub unsafe fn select_boolean_constant(
        &self,
        output: register_x64::Register,
        jump_func: Ptr<function_5<*const __policy_storage, *mut Label, u32>>,
    ) {
        let mut done = Label::new();
        let mut set_true = Label::new();
        jump_func.call(set_true.p(), LabelDistance::Near);
        self.basm.load_root(output, RootIndex::FalseValue);
        self.basm.jump(done.p(), LabelDistance::Near);
        self.basm.bind(set_true.p());
        self.basm.load_root(output, RootIndex::TrueValue);
        self.basm.bind(done.p());
    }

    /// Position mapping.
    pub unsafe fn add_position(&self) {
        self.bytecode_offset_table_builder.add_position(self.basm.pc_offset() as usize);
    }

    pub unsafe fn pre_visit_single_bytecode(&self) {
        match self.iterator().current_bytecode() {
            Bytecode::JumpLoop => {
                self.ensure_label(self.iterator().get_jump_target_offset(), StrongAlias::new(true));
            }
            _ => {}
        }
    }

    pub unsafe fn visit_single_bytecode(&self) {
        let offset = self.iterator().current_offset();
        if self.is_jump_target(offset) {
            self.basm.bind(self.labels.offset(offset as isize));
        }
        // This is required when CFI is enabled.
        if self.is_indirect_jump_target(offset) {
            self.basm.jump_target();
        }
        self.verify_frame();
        let bytecode = self.iterator().current_bytecode();
        match bytecode {
            Bytecode::Wide => {
                self.visit_wide();
            }
            Bytecode::ExtraWide => {
                self.visit_extra_wide();
            }
            Bytecode::DebugBreakWide => {
                self.visit_debug_break_wide();
            }
            Bytecode::DebugBreakExtraWide => {
                self.visit_debug_break_extra_wide();
            }
            Bytecode::DebugBreak0 => {
                self.visit_debug_break0();
            }
            Bytecode::DebugBreak1 => {
                self.visit_debug_break1();
            }
            Bytecode::DebugBreak2 => {
                self.visit_debug_break2();
            }
            Bytecode::DebugBreak3 => {
                self.visit_debug_break3();
            }
            Bytecode::DebugBreak4 => {
                self.visit_debug_break4();
            }
            Bytecode::DebugBreak5 => {
                self.visit_debug_break5();
            }
            Bytecode::DebugBreak6 => {
                self.visit_debug_break6();
            }
            Bytecode::Ldar => {
                self.visit_ldar();
            }
            Bytecode::LdaZero => {
                self.visit_lda_zero();
            }
            Bytecode::LdaSmi => {
                self.visit_lda_smi();
            }
            Bytecode::LdaUndefined => {
                self.visit_lda_undefined();
            }
            Bytecode::LdaNull => {
                self.visit_lda_null();
            }
            Bytecode::LdaTheHole => {
                self.visit_lda_the_hole();
            }
            Bytecode::LdaTdzHole => {
                self.visit_lda_tdz_hole();
            }
            Bytecode::LdaTrue => {
                self.visit_lda_true();
            }
            Bytecode::LdaFalse => {
                self.visit_lda_false();
            }
            Bytecode::LdaConstant => {
                self.visit_lda_constant();
            }
            Bytecode::LdaContextSlotNoCell => {
                self.visit_lda_context_slot_no_cell();
            }
            Bytecode::LdaContextSlot => {
                self.visit_lda_context_slot();
            }
            Bytecode::LdaImmutableContextSlot => {
                self.visit_lda_immutable_context_slot();
            }
            Bytecode::LdaCurrentContextSlotNoCell => {
                self.visit_lda_current_context_slot_no_cell();
            }
            Bytecode::LdaCurrentContextSlot => {
                self.visit_lda_current_context_slot();
            }
            Bytecode::LdaImmutableCurrentContextSlot => {
                self.visit_lda_immutable_current_context_slot();
            }
            Bytecode::Star => {
                self.visit_star();
            }
            Bytecode::Mov => {
                self.visit_mov();
            }
            Bytecode::PushContext => {
                self.visit_push_context();
            }
            Bytecode::PopContext => {
                self.visit_pop_context();
            }
            Bytecode::TestReferenceEqual => {
                self.visit_test_reference_equal();
            }
            Bytecode::TestUndetectable => {
                self.visit_test_undetectable();
            }
            Bytecode::TestNull => {
                self.visit_test_null();
            }
            Bytecode::TestUndefined => {
                self.visit_test_undefined();
            }
            Bytecode::TestTypeOf => {
                self.visit_test_type_of();
            }
            Bytecode::LdaGlobal => {
                self.visit_lda_global();
            }
            Bytecode::LdaGlobalInsideTypeof => {
                self.visit_lda_global_inside_typeof();
            }
            Bytecode::StaGlobal => {
                self.visit_sta_global();
            }
            Bytecode::StaContextSlotNoCell => {
                self.visit_sta_context_slot_no_cell();
            }
            Bytecode::StaCurrentContextSlotNoCell => {
                self.visit_sta_current_context_slot_no_cell();
            }
            Bytecode::StaContextSlot => {
                self.visit_sta_context_slot();
            }
            Bytecode::StaCurrentContextSlot => {
                self.visit_sta_current_context_slot();
            }
            Bytecode::LdaLookupSlot => {
                self.visit_lda_lookup_slot();
            }
            Bytecode::LdaLookupContextSlotNoCell => {
                self.visit_lda_lookup_context_slot_no_cell();
            }
            Bytecode::LdaLookupContextSlot => {
                self.visit_lda_lookup_context_slot();
            }
            Bytecode::LdaLookupGlobalSlot => {
                self.visit_lda_lookup_global_slot();
            }
            Bytecode::LdaLookupSlotInsideTypeof => {
                self.visit_lda_lookup_slot_inside_typeof();
            }
            Bytecode::LdaLookupContextSlotNoCellInsideTypeof => {
                self.visit_lda_lookup_context_slot_no_cell_inside_typeof();
            }
            Bytecode::LdaLookupContextSlotInsideTypeof => {
                self.visit_lda_lookup_context_slot_inside_typeof();
            }
            Bytecode::LdaLookupGlobalSlotInsideTypeof => {
                self.visit_lda_lookup_global_slot_inside_typeof();
            }
            Bytecode::StaLookupSlot => {
                self.visit_sta_lookup_slot();
            }
            Bytecode::GetNamedProperty => {
                self.visit_get_named_property();
            }
            Bytecode::GetNamedPropertyFromSuper => {
                self.visit_get_named_property_from_super();
            }
            Bytecode::GetKeyedProperty => {
                self.visit_get_keyed_property();
            }
            Bytecode::GetEnumeratedKeyedProperty => {
                self.visit_get_enumerated_keyed_property();
            }
            Bytecode::GetPrivateField => {
                self.visit_get_private_field();
            }
            Bytecode::LdaModuleVariable => {
                self.visit_lda_module_variable();
            }
            Bytecode::StaModuleVariable => {
                self.visit_sta_module_variable();
            }
            Bytecode::SetNamedProperty => {
                self.visit_set_named_property();
            }
            Bytecode::DefineNamedOwnProperty => {
                self.visit_define_named_own_property();
            }
            Bytecode::DefineNamedOwnPropertyInLiteral => {
                self.visit_define_named_own_property_in_literal();
            }
            Bytecode::SetKeyedProperty => {
                self.visit_set_keyed_property();
            }
            Bytecode::DefineKeyedOwnProperty => {
                self.visit_define_keyed_own_property();
            }
            Bytecode::StaInArrayLiteral => {
                self.visit_sta_in_array_literal();
            }
            Bytecode::DefineKeyedOwnPropertyInLiteral => {
                self.visit_define_keyed_own_property_in_literal();
            }
            Bytecode::SetPrototypeProperties => {
                self.visit_set_prototype_properties();
            }
            Bytecode::SetPrivateField => {
                self.visit_set_private_field();
            }
            Bytecode::Add => {
                self.visit_add();
            }
            Bytecode::Sub => {
                self.visit_sub();
            }
            Bytecode::Mul => {
                self.visit_mul();
            }
            Bytecode::Div => {
                self.visit_div();
            }
            Bytecode::Mod => {
                self.visit_mod();
            }
            Bytecode::Exp => {
                self.visit_exp();
            }
            Bytecode::BitwiseOr => {
                self.visit_bitwise_or();
            }
            Bytecode::BitwiseXor => {
                self.visit_bitwise_xor();
            }
            Bytecode::BitwiseAnd => {
                self.visit_bitwise_and();
            }
            Bytecode::ShiftLeft => {
                self.visit_shift_left();
            }
            Bytecode::ShiftRight => {
                self.visit_shift_right();
            }
            Bytecode::ShiftRightLogical => {
                self.visit_shift_right_logical();
            }
            Bytecode::Add_StringConstant_Internalize => {
                self.visit_add_string_constant_internalize();
            }
            Bytecode::AddSmi => {
                self.visit_add_smi();
            }
            Bytecode::SubSmi => {
                self.visit_sub_smi();
            }
            Bytecode::MulSmi => {
                self.visit_mul_smi();
            }
            Bytecode::DivSmi => {
                self.visit_div_smi();
            }
            Bytecode::ModSmi => {
                self.visit_mod_smi();
            }
            Bytecode::ExpSmi => {
                self.visit_exp_smi();
            }
            Bytecode::BitwiseOrSmi => {
                self.visit_bitwise_or_smi();
            }
            Bytecode::BitwiseXorSmi => {
                self.visit_bitwise_xor_smi();
            }
            Bytecode::BitwiseAndSmi => {
                self.visit_bitwise_and_smi();
            }
            Bytecode::ShiftLeftSmi => {
                self.visit_shift_left_smi();
            }
            Bytecode::ShiftRightSmi => {
                self.visit_shift_right_smi();
            }
            Bytecode::ShiftRightLogicalSmi => {
                self.visit_shift_right_logical_smi();
            }
            Bytecode::Inc => {
                self.visit_inc();
            }
            Bytecode::Dec => {
                self.visit_dec();
            }
            Bytecode::Negate => {
                self.visit_negate();
            }
            Bytecode::BitwiseNot => {
                self.visit_bitwise_not();
            }
            Bytecode::ToBooleanLogicalNot => {
                self.visit_to_boolean_logical_not();
            }
            Bytecode::LogicalNot => {
                self.visit_logical_not();
            }
            Bytecode::TypeOf => {
                self.visit_type_of();
            }
            Bytecode::DeletePropertyStrict => {
                self.visit_delete_property_strict();
            }
            Bytecode::DeletePropertySloppy => {
                self.visit_delete_property_sloppy();
            }
            Bytecode::GetSuperConstructor => {
                self.visit_get_super_constructor();
            }
            Bytecode::FindNonDefaultConstructorOrConstruct => {
                self.visit_find_non_default_constructor_or_construct();
            }
            Bytecode::CallAnyReceiver => {
                self.visit_call_any_receiver();
            }
            Bytecode::CallProperty => {
                self.visit_call_property();
            }
            Bytecode::CallProperty0 => {
                self.visit_call_property0();
            }
            Bytecode::CallProperty1 => {
                self.visit_call_property1();
            }
            Bytecode::CallProperty2 => {
                self.visit_call_property2();
            }
            Bytecode::CallUndefinedReceiver => {
                self.visit_call_undefined_receiver();
            }
            Bytecode::CallUndefinedReceiver0 => {
                self.visit_call_undefined_receiver0();
            }
            Bytecode::CallUndefinedReceiver1 => {
                self.visit_call_undefined_receiver1();
            }
            Bytecode::CallUndefinedReceiver2 => {
                self.visit_call_undefined_receiver2();
            }
            Bytecode::CallWithSpread => {
                self.visit_call_with_spread();
            }
            Bytecode::CallRuntime => {
                self.visit_call_runtime();
            }
            Bytecode::CallRuntimeForPair => {
                self.visit_call_runtime_for_pair();
            }
            Bytecode::CallJSRuntime => {
                self.visit_call_js_runtime();
            }
            Bytecode::InvokeIntrinsic => {
                self.visit_invoke_intrinsic();
            }
            Bytecode::Construct => {
                self.visit_construct();
            }
            Bytecode::ConstructWithSpread => {
                self.visit_construct_with_spread();
            }
            Bytecode::ConstructForwardAllArgs => {
                self.visit_construct_forward_all_args();
            }
            Bytecode::TestEqual => {
                self.visit_test_equal();
            }
            Bytecode::TestEqualStrict => {
                self.visit_test_equal_strict();
            }
            Bytecode::TestLessThan => {
                self.visit_test_less_than();
            }
            Bytecode::TestGreaterThan => {
                self.visit_test_greater_than();
            }
            Bytecode::TestLessThanOrEqual => {
                self.visit_test_less_than_or_equal();
            }
            Bytecode::TestGreaterThanOrEqual => {
                self.visit_test_greater_than_or_equal();
            }
            Bytecode::TestInstanceOf => {
                self.visit_test_instance_of();
            }
            Bytecode::TestIn => {
                self.visit_test_in();
            }
            Bytecode::ToName => {
                self.visit_to_name();
            }
            Bytecode::ToNumber => {
                self.visit_to_number();
            }
            Bytecode::ToNumeric => {
                self.visit_to_numeric();
            }
            Bytecode::ToObject => {
                self.visit_to_object();
            }
            Bytecode::ToString => {
                self.visit_to_string();
            }
            Bytecode::ToBoolean => {
                self.visit_to_boolean();
            }
            Bytecode::CreateRegExpLiteral => {
                self.visit_create_regexp_literal();
            }
            Bytecode::CreateArrayLiteral => {
                self.visit_create_array_literal();
            }
            Bytecode::CreateArrayFromIterable => {
                self.visit_create_array_from_iterable();
            }
            Bytecode::CreateEmptyArrayLiteral => {
                self.visit_create_empty_array_literal();
            }
            Bytecode::CreateObjectLiteral => {
                self.visit_create_object_literal();
            }
            Bytecode::CreateEmptyObjectLiteral => {
                self.visit_create_empty_object_literal();
            }
            Bytecode::CloneObject => {
                self.visit_clone_object();
            }
            Bytecode::GetTemplateObject => {
                self.visit_get_template_object();
            }
            Bytecode::CreateClosure => {
                self.visit_create_closure();
            }
            Bytecode::CreateBlockContext => {
                self.visit_create_block_context();
            }
            Bytecode::CreateCatchContext => {
                self.visit_create_catch_context();
            }
            Bytecode::CreateFunctionContext => {
                self.visit_create_function_context();
            }
            Bytecode::CreateFunctionContextWithCells => {
                self.visit_create_function_context_with_cells();
            }
            Bytecode::CreateEvalContext => {
                self.visit_create_eval_context();
            }
            Bytecode::CreateWithContext => {
                self.visit_create_with_context();
            }
            Bytecode::CreateMappedArguments => {
                self.visit_create_mapped_arguments();
            }
            Bytecode::CreateUnmappedArguments => {
                self.visit_create_unmapped_arguments();
            }
            Bytecode::CreateRestParameter => {
                self.visit_create_rest_parameter();
            }
            Bytecode::JumpLoop => {
                self.visit_jump_loop();
            }
            Bytecode::Jump => {
                self.visit_jump();
            }
            Bytecode::JumpConstant => {
                self.visit_jump_constant();
            }
            Bytecode::JumpIfNullConstant => {
                self.visit_jump_if_null_constant();
            }
            Bytecode::JumpIfNotNullConstant => {
                self.visit_jump_if_not_null_constant();
            }
            Bytecode::JumpIfUndefinedConstant => {
                self.visit_jump_if_undefined_constant();
            }
            Bytecode::JumpIfNotUndefinedConstant => {
                self.visit_jump_if_not_undefined_constant();
            }
            Bytecode::JumpIfUndefinedOrNullConstant => {
                self.visit_jump_if_undefined_or_null_constant();
            }
            Bytecode::JumpIfTrueConstant => {
                self.visit_jump_if_true_constant();
            }
            Bytecode::JumpIfFalseConstant => {
                self.visit_jump_if_false_constant();
            }
            Bytecode::JumpIfJSReceiverConstant => {
                self.visit_jump_if_js_receiver_constant();
            }
            Bytecode::JumpIfForInDoneConstant => {
                self.visit_jump_if_for_in_done_constant();
            }
            Bytecode::JumpIfToBooleanTrueConstant => {
                self.visit_jump_if_to_boolean_true_constant();
            }
            Bytecode::JumpIfToBooleanFalseConstant => {
                self.visit_jump_if_to_boolean_false_constant();
            }
            Bytecode::JumpIfToBooleanTrue => {
                self.visit_jump_if_to_boolean_true();
            }
            Bytecode::JumpIfToBooleanFalse => {
                self.visit_jump_if_to_boolean_false();
            }
            Bytecode::JumpIfTrue => {
                self.visit_jump_if_true();
            }
            Bytecode::JumpIfFalse => {
                self.visit_jump_if_false();
            }
            Bytecode::JumpIfNull => {
                self.visit_jump_if_null();
            }
            Bytecode::JumpIfNotNull => {
                self.visit_jump_if_not_null();
            }
            Bytecode::JumpIfUndefined => {
                self.visit_jump_if_undefined();
            }
            Bytecode::JumpIfNotUndefined => {
                self.visit_jump_if_not_undefined();
            }
            Bytecode::JumpIfUndefinedOrNull => {
                self.visit_jump_if_undefined_or_null();
            }
            Bytecode::JumpIfJSReceiver => {
                self.visit_jump_if_js_receiver();
            }
            Bytecode::JumpIfForInDone => {
                self.visit_jump_if_for_in_done();
            }
            Bytecode::SwitchOnSmiNoFeedback => {
                self.visit_switch_on_smi_no_feedback();
            }
            Bytecode::ForInEnumerate => {
                self.visit_for_in_enumerate();
            }
            Bytecode::ForInPrepare => {
                self.visit_for_in_prepare();
            }
            Bytecode::ForInNext => {
                self.visit_for_in_next();
            }
            Bytecode::ForInStep => {
                self.visit_for_in_step();
            }
            Bytecode::ForOfNext => {
                self.visit_for_of_next();
            }
            Bytecode::SetPendingMessage => {
                self.visit_set_pending_message();
            }
            Bytecode::Throw => {
                self.visit_throw();
            }
            Bytecode::ReThrow => {
                self.visit_re_throw();
            }
            Bytecode::Return => {
                self.visit_return();
            }
            Bytecode::ThrowReferenceErrorIfTdzHole => {
                self.visit_throw_reference_error_if_tdz_hole();
            }
            Bytecode::ThrowSuperNotCalledIfTdzHole => {
                self.visit_throw_super_not_called_if_tdz_hole();
            }
            Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole => {
                self.visit_throw_super_already_called_if_not_tdz_hole();
            }
            Bytecode::ThrowIfNotSuperConstructor => {
                self.visit_throw_if_not_super_constructor();
            }
            Bytecode::SwitchOnGeneratorState => {
                self.visit_switch_on_generator_state();
            }
            Bytecode::SuspendGenerator => {
                self.visit_suspend_generator();
            }
            Bytecode::ResumeGenerator => {
                self.visit_resume_generator();
            }
            Bytecode::GetIterator => {
                self.visit_get_iterator();
            }
            Bytecode::ArrayDestructure => {
                self.visit_array_destructure();
            }
            Bytecode::Debugger => {
                self.visit_debugger();
            }
            Bytecode::IncBlockCounter => {
                self.visit_inc_block_counter();
            }
            Bytecode::Abort => {
                self.visit_abort();
            }
            Bytecode::Star15 => {
                self.visit_star15();
            }
            Bytecode::Star14 => {
                self.visit_star14();
            }
            Bytecode::Star13 => {
                self.visit_star13();
            }
            Bytecode::Star12 => {
                self.visit_star12();
            }
            Bytecode::Star11 => {
                self.visit_star11();
            }
            Bytecode::Star10 => {
                self.visit_star10();
            }
            Bytecode::Star9 => {
                self.visit_star9();
            }
            Bytecode::Star8 => {
                self.visit_star8();
            }
            Bytecode::Star7 => {
                self.visit_star7();
            }
            Bytecode::Star6 => {
                self.visit_star6();
            }
            Bytecode::Star5 => {
                self.visit_star5();
            }
            Bytecode::Star4 => {
                self.visit_star4();
            }
            Bytecode::Star3 => {
                self.visit_star3();
            }
            Bytecode::Star2 => {
                self.visit_star2();
            }
            Bytecode::Star1 => {
                self.visit_star1();
            }
            Bytecode::Star0 => {
                self.visit_star0();
            }
            Bytecode::Illegal => {
                self.visit_illegal();
            }
        }
    }

    pub unsafe fn verify_frame(&self) {
        if FlagValues::SLOW_DEBUG_CODE.to_value() {
            self.basm.record_comment(c" -- Verify frame size".p());
            self.verify_frame_size();
            self.basm.record_comment(c" -- Verify feedback vector".p());
            {
                rt::object!(temps = ScratchRegisterScope::construct(self.basm.p()));
                let scratch = temps.acquire_scratch();
                self.basm.move_operand(scratch, self.basm.feedback_vector_operand());
                let mut is_smi = Label::new();
                let mut is_ok = Label::new();
                self.basm.jump_if_smi(scratch, is_smi.p(), LabelDistance::Far);
                self.basm.jump_if_object_type_fast(
                    Condition::EQUAL,
                    scratch,
                    instance_types::FEEDBACK_VECTOR_TYPE,
                    is_ok.p(),
                    LabelDistance::Far,
                );
                self.basm.bind(is_smi.p());
                self.basm.masm().abort(AbortReason::ExpectedFeedbackVector);
                self.basm.bind(is_ok.p());
            }
            // TODO(leszeks): More verification.
        }
    }

    pub unsafe fn update_interrupt_budget_and_jump_to_label(
        &self,
        weight: i32,
        label: Ptr<Label>,
        skip_interrupt_label: Ptr<Label>,
        stack_check_behavior: BaselineCompilerStackCheckBehavior,
    ) {
        if weight != 0 {
            self.basm.add_to_interrupt_budget_and_jump_if_not_exceeded(weight, skip_interrupt_label);
            rt::dcheck!(weight < 0);
            self.call_runtime::<_, PushHelper<Operand>>(
                if matches!(stack_check_behavior, BaselineCompilerStackCheckBehavior::EnableStackCheck) {
                    FunctionId::BytecodeBudgetInterruptWithStackCheck_Sparkplug
                } else {
                    FunctionId::BytecodeBudgetInterrupt_Sparkplug
                },
                self.basm.function_operand(),
            );
        }
        if !label.is_null() {
            self.basm.jump(label, LabelDistance::Far);
        }
    }

    pub unsafe fn jump_if_root(&self, root: RootIndex) {
        self.basm.jump_if_root(
            INTERPRETER_ACCUMULATOR_REGISTER,
            root,
            self.build_forward_jump_label(),
            LabelDistance::Far,
        );
    }

    pub unsafe fn jump_if_not_root(&self, root: RootIndex) {
        self.basm.jump_if_not_root(
            INTERPRETER_ACCUMULATOR_REGISTER,
            root,
            self.build_forward_jump_label(),
            LabelDistance::Far,
        );
    }

    pub unsafe fn build_forward_jump_label(&self) -> Ptr<Label> {
        let target_offset = self.iterator().get_jump_target_offset();
        self.ensure_label(target_offset, StrongAlias::new(false))
    }

    pub unsafe fn call_builtin_register(
        &self,
        args: Register,
        args_2: register_x64::Register,
        args_3: u32,
        args_4: Register,
        args_5: TaggedTaggedIndex,
        args_6: RootIndex,
        args_7: RegisterList,
    ) {
        move_arguments_for_builtin_register(self.basm.p(), args, args_2, args_3, args_4, args_5, args_6, args_7);
        self.basm.call_builtin(builtin::ConstructWithSpread_Baseline);
    }

    pub unsafe fn tail_call_builtin(&self, args: i32, args_2: i32) {
        move_arguments_for_builtin_with_2_args::<
            _,
            _,
            BaselineLeaveFrameDescriptor,
            1,
            _,
            { BaselineLeaveFrameDescriptor::NO_CONTEXT },
        >(self.basm.p(), args, args_2);
        self.basm.tail_call_builtin(builtin::BaselineLeaveFrame);
    }

    pub unsafe fn call_runtime_2(&self, function: FunctionId) {
        self.basm.load_context(CONTEXT_REGISTER);
        let nargs = self.basm.push_2();
        self.basm.call_runtime(function, nargs);
    }

    pub unsafe fn call_runtime_object_boilerplate_description(
        &self,
        function: FunctionId,
        args: register_x64::Register,
        args_2: Handle_2<ObjectBoilerplateDescription>,
        args_3: register_x64::Register,
        args_4: TaggedSmi,
    ) {
        self.basm.load_context(CONTEXT_REGISTER);
        let nargs = self.basm.push_object_boilerplate_description(args, args_2, args_3, args_4);
        self.basm.call_runtime(function, nargs);
    }

    pub unsafe fn call_runtime_register(
        &self,
        function: FunctionId,
        args: Register,
        args_2: Register,
        args_3: register_x64::Register,
        args_4: TaggedSmi,
        args_5: Operand,
        args_6: TaggedTaggedIndex,
    ) {
        self.basm.load_context(CONTEXT_REGISTER);
        let nargs = self.basm.push_register_register(args, args_2, args_3, args_4, args_5, args_6);
        self.basm.call_runtime(function, nargs);
    }

    /// Jumps based on calling ToBoolean on INTERPRETER_ACCUMULATOR_REGISTER.
    /// Returns into INTERPRETER_ACCUMULATOR_REGISTER
    pub unsafe fn jump_if_to_boolean(&self, do_jump_if_true: bool, label: Ptr<Label>, distance: LabelDistance) {
        let mut no_jump = Label::new();
        if do_jump_if_true {
            self.basm.jump_if_static_root_to_boolean(
                INTERPRETER_ACCUMULATOR_REGISTER,
                label,
                distance,
                no_jump.p(),
                LabelDistance::Near,
            );
        } else {
            self.basm.jump_if_static_root_to_boolean(
                INTERPRETER_ACCUMULATOR_REGISTER,
                no_jump.p(),
                LabelDistance::Near,
                label,
                distance,
            );
        }
        self.call_builtin_with_arg::<{ builtin::ToBooleanForBaselineJump }, _, ArgumentSettingHelper_2<ToBooleanForBaselineJumpDescriptor, 0, register_x64::Register>, _, ToBooleanForBaselineJumpDescriptor, { ToBooleanForBaselineJumpDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER);
        // ToBooleanForBaselineJump returns the ToBoolean value into return reg 1, and
        // the original value into INTERPRETER_ACCUMULATOR_REGISTER, so we don't have
        // to worry about it getting clobbered.
        self.basm.jump_if_smi_condition(
            if do_jump_if_true { Condition::NOT_EQUAL } else { Condition::EQUAL },
            RETURN_REGISTER1,
            Smi::from_int(0),
            label,
            distance,
        );
        self.basm.bind(no_jump.p());
    }

    pub unsafe fn visit_lda_zero(&self) { self.basm.move_smi(INTERPRETER_ACCUMULATOR_REGISTER, Smi::from_int(0)); }

    pub unsafe fn visit_lda_smi(&self) {
        let constant = Smi::from_int(self.iterator().get_immediate_operand(0));
        self.basm.move_smi(INTERPRETER_ACCUMULATOR_REGISTER, constant);
    }

    pub unsafe fn visit_lda_undefined(&self) {
        self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::UndefinedValue);
    }

    pub unsafe fn visit_lda_null(&self) { self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::NullValue); }

    pub unsafe fn visit_lda_the_hole(&self) {
        self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TheHoleValue);
    }

    pub unsafe fn visit_lda_tdz_hole(&self) {
        self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TdzHoleValue);
    }

    pub unsafe fn visit_lda_true(&self) { self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue); }

    pub unsafe fn visit_lda_false(&self) {
        self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::FalseValue);
    }

    pub unsafe fn visit_lda_constant(&self) { self.load_constant(INTERPRETER_ACCUMULATOR_REGISTER, 0); }

    pub unsafe fn visit_lda_global(&self) {
        self.call_builtin_with_2_args::<{ builtin::LoadGlobalICBaseline }, _, _, LoadGlobalBaselineDescriptor, 1, _, { LoadGlobalBaselineDescriptor::NO_CONTEXT }>(/* name */ self.constant::<Name>(0), self.feedback_slot_as_tagged(1)); // slot
    }

    pub unsafe fn visit_lda_global_inside_typeof(&self) {
        self.call_builtin_with_2_args::<{ builtin::LoadGlobalICInsideTypeofBaseline }, _, _, LoadGlobalBaselineDescriptor, 1, _, { LoadGlobalBaselineDescriptor::NO_CONTEXT }>(/* name */ self.constant::<Name>(0), self.feedback_slot_as_tagged(1)); // slot
    }

    pub unsafe fn visit_sta_global(&self) {
        self.call_builtin_with_3_args::<{ builtin::StoreGlobalICBaseline }, _, _, _, StoreGlobalBaselineDescriptor, 2, _, { StoreGlobalBaselineDescriptor::NO_CONTEXT }>(/* name */ self.constant::<Name>(0), /* value */ INTERPRETER_ACCUMULATOR_REGISTER, self.feedback_slot_as_tagged(1)); // slot
    }

    pub unsafe fn visit_push_context(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let context = scratch_scope.acquire_scratch();
        self.basm.load_context(context);
        self.basm.store_context(INTERPRETER_ACCUMULATOR_REGISTER);
        self.store_register(0, context);
    }

    pub unsafe fn visit_pop_context(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let context = scratch_scope.acquire_scratch();
        self.load_register(context, 0);
        self.basm.store_context(context);
    }

    pub unsafe fn visit_lda_context_slot_no_cell(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let context = scratch_scope.acquire_scratch();
        self.load_register(context, 0);
        let index = self.context_slot(1);
        let depth = self.uint(2);
        self.basm.lda_context_slot_no_cell(
            context,
            index,
            depth,
            CompressionMode::Default,
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_lda_context_slot(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let context = scratch_scope.acquire_scratch();
        let mut done = Label::new();
        self.load_register(context, 0);
        let index = self.context_slot(1);
        let depth = self.uint(2);
        self.basm.lda_context_slot_no_cell(
            context,
            index,
            depth,
            CompressionMode::ForceDecompression,
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
        self.basm.jump_if_smi(INTERPRETER_ACCUMULATOR_REGISTER, done.p(), LabelDistance::Far);
        self.basm.jump_if_object_type_fast(
            Condition::NOT_EQUAL,
            INTERPRETER_ACCUMULATOR_REGISTER,
            instance_types::CONTEXT_CELL_TYPE,
            done.p(),
            LabelDistance::Near,
        );
        // TODO(victorgomes): inline trivial constant value read from context cell.
        self.call_builtin_with_3_args::<{ builtin::LoadFromContextCell }, _, _, _, LoadFromContextCellDescriptor, 2, (), { LoadFromContextCellDescriptor::NO_CONTEXT }>(/* heap number */ INTERPRETER_ACCUMULATOR_REGISTER, /* context */ context, Smi::from_int(index as i32)); // slot
        self.basm.bind(done.p());
    }

    pub unsafe fn visit_lda_immutable_context_slot(&self) { self.visit_lda_context_slot_no_cell(); }

    pub unsafe fn visit_lda_current_context_slot_no_cell(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let context = scratch_scope.acquire_scratch();
        self.basm.load_context(context);
        self.basm.load_tagged_field(
            INTERPRETER_ACCUMULATOR_REGISTER,
            context,
            Context::offset_of_element_at(self.context_slot(0) as i32),
        );
    }

    pub unsafe fn visit_lda_current_context_slot(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let context = scratch_scope.acquire_scratch();
        let mut done = Label::new();
        let index = self.context_slot(0);
        self.basm.load_context(context);
        self.basm.load_tagged_field(
            INTERPRETER_ACCUMULATOR_REGISTER,
            context,
            Context::offset_of_element_at(index as i32),
        );
        self.basm.jump_if_smi(INTERPRETER_ACCUMULATOR_REGISTER, done.p(), LabelDistance::Far);
        self.basm.jump_if_object_type_fast(
            Condition::NOT_EQUAL,
            INTERPRETER_ACCUMULATOR_REGISTER,
            instance_types::CONTEXT_CELL_TYPE,
            done.p(),
            LabelDistance::Near,
        );
        // TODO(victorgomes): inline trivial constant value read from context cell.
        self.call_builtin_with_3_args::<{ builtin::LoadFromContextCell }, _, _, _, LoadFromContextCellDescriptor, 2, (), { LoadFromContextCellDescriptor::NO_CONTEXT }>(/* heap number */ INTERPRETER_ACCUMULATOR_REGISTER, /* context */ context, Smi::from_int(index as i32)); // slot
        self.basm.bind(done.p());
    }

    pub unsafe fn visit_lda_immutable_current_context_slot(&self) { self.visit_lda_current_context_slot_no_cell(); }

    pub unsafe fn visit_sta_context_slot_no_cell(&self) {
        let value = WriteBarrierDescriptor::value_register();
        let context = WriteBarrierDescriptor::object_register();
        rt::dcheck!(!are_aliased(value, context, INTERPRETER_ACCUMULATOR_REGISTER));
        self.basm.move__2(value, INTERPRETER_ACCUMULATOR_REGISTER);
        self.load_register(context, 0);
        let index = self.context_slot(1);
        let depth = self.uint(2);
        self.basm.sta_context_slot_no_cell(context, value, index, depth);
    }

    pub unsafe fn visit_sta_current_context_slot_no_cell(&self) {
        let value = WriteBarrierDescriptor::value_register();
        let context = WriteBarrierDescriptor::object_register();
        rt::dcheck!(!are_aliased(value, context, INTERPRETER_ACCUMULATOR_REGISTER));
        self.basm.move__2(value, INTERPRETER_ACCUMULATOR_REGISTER);
        self.basm.load_context(context);
        self.basm.store_tagged_field_with_write_barrier(
            context,
            Context::offset_of_element_at(self.context_slot(0) as i32),
            value,
        );
    }

    pub unsafe fn visit_sta_context_slot(&self) {
        let value = WriteBarrierDescriptor::value_register();
        let context = WriteBarrierDescriptor::object_register();
        rt::dcheck!(!are_aliased(value, context, INTERPRETER_ACCUMULATOR_REGISTER));
        self.basm.move__2(value, INTERPRETER_ACCUMULATOR_REGISTER);
        self.load_register(context, 0);
        rt::object!(accumulator_scope = SaveAccumulatorScope::construct(self.p(), self.basm.p()));
        self.call_builtin_with_4_args::<{ builtin::StoreContextElementBaseline }, _, _, _, _, StoreContextElementBaselineDescriptor, 1, 2, 3, (), (), { StoreContextElementBaselineDescriptor::NO_CONTEXT }>(/* context */ context, /* value */ value, /* slot */ self.context_slot_as_smi(1), self.uint_as_tagged(2)); // depth
    }

    pub unsafe fn visit_sta_current_context_slot(&self) {
        let value = WriteBarrierDescriptor::value_register();
        // DCHECK(!are_aliased(value, INTERPRETER_ACCUMULATOR_REGISTER));
        rt::object!(accumulator_scope = SaveAccumulatorScope::construct(self.p(), self.basm.p()));
        self.basm.move__2(value, INTERPRETER_ACCUMULATOR_REGISTER);
        self.call_builtin_with_2_args::<{ builtin::StoreCurrentContextElementBaseline }, _, _, StoreCurrentContextElementBaselineDescriptor, 1, _, { StoreCurrentContextElementBaselineDescriptor::NO_CONTEXT }>(/* value */ value, self.context_slot_as_smi(0)); // slot
    }

    pub unsafe fn visit_lda_lookup_slot(&self) {
        self.call_runtime::<_, PushHelper<Handle_2<Name>>>(FunctionId::LoadLookupSlot, self.constant::<Name>(0));
    }

    pub unsafe fn visit_lda_lookup_context_slot_no_cell(&self) {
        self.call_builtin_with_3_args::<{ builtin::LookupContextNoCellBaseline }, _, _, _, LookupBaselineDescriptor, 2, _, { LookupBaselineDescriptor::NO_CONTEXT }>(self.constant::<Name>(0), self.uint_as_tagged(2), self.context_slot_as_tagged(1));
    }

    pub unsafe fn visit_lda_lookup_context_slot(&self) {
        self.call_builtin_with_3_args::<{ builtin::LookupScriptContextBaseline }, _, _, _, LookupBaselineDescriptor, 2, _, { LookupBaselineDescriptor::NO_CONTEXT }>(self.constant::<Name>(0), self.uint_as_tagged(2), self.context_slot_as_tagged(1));
    }

    pub unsafe fn visit_lda_lookup_global_slot(&self) {
        self.call_builtin_with_3_args::<{ builtin::LookupGlobalICBaseline }, _, _, _, LookupBaselineDescriptor, 2, _, { LookupBaselineDescriptor::NO_CONTEXT }>(self.constant::<Name>(0), self.uint_as_tagged(2), self.feedback_slot_as_tagged(1));
    }

    pub unsafe fn visit_lda_lookup_slot_inside_typeof(&self) {
        self.call_runtime::<_, PushHelper<Handle_2<Name>>>(
            FunctionId::LoadLookupSlotInsideTypeof,
            self.constant::<Name>(0),
        );
    }

    pub unsafe fn visit_lda_lookup_context_slot_no_cell_inside_typeof(&self) {
        self.call_builtin_with_3_args::<{ builtin::LookupContextNoCellInsideTypeofBaseline }, _, _, _, LookupBaselineDescriptor, 2, _, { LookupBaselineDescriptor::NO_CONTEXT }>(self.constant::<Name>(0), self.uint_as_tagged(2), self.context_slot_as_tagged(1));
    }

    pub unsafe fn visit_lda_lookup_context_slot_inside_typeof(&self) {
        self.call_builtin_with_3_args::<{ builtin::LookupContextInsideTypeofBaseline }, _, _, _, LookupBaselineDescriptor, 2, _, { LookupBaselineDescriptor::NO_CONTEXT }>(self.constant::<Name>(0), self.uint_as_tagged(2), self.context_slot_as_tagged(1));
    }

    pub unsafe fn visit_lda_lookup_global_slot_inside_typeof(&self) {
        self.call_builtin_with_3_args::<{ builtin::LookupGlobalICInsideTypeofBaseline }, _, _, _, LookupBaselineDescriptor, 2, _, { LookupBaselineDescriptor::NO_CONTEXT }>(self.constant::<Name>(0), self.uint_as_tagged(2), self.feedback_slot_as_tagged(1));
    }

    pub unsafe fn visit_sta_lookup_slot(&self) {
        let flags = self.flag8(1);
        let mut function_id = FunctionId::DebugBreakOnBytecode;
        if (flags & BitField::<LanguageMode, 0, 1, u8>::MASK_LANGUAGE_MODE as u32) != 0 {
            function_id = FunctionId::StoreLookupSlot_Strict;
        } else if (flags & BitField::<bool, 1, 1, u8>::MASK_BOOL as u32) != 0 {
            function_id = FunctionId::StoreLookupSlot_SloppyHoisting;
        } else {
            function_id = FunctionId::StoreLookupSlot_Sloppy;
        }
        self.call_runtime_3(function_id, /* name */ self.constant::<Name>(0), INTERPRETER_ACCUMULATOR_REGISTER); // value
    }

    pub unsafe fn visit_ldar(&self) { self.load_register(INTERPRETER_ACCUMULATOR_REGISTER, 0); }

    pub unsafe fn visit_star(&self) { self.store_register(0, INTERPRETER_ACCUMULATOR_REGISTER); }

    pub unsafe fn visit_star0(&self) {
        self.basm.store_register(Register::from_short_star(Bytecode::Star0), INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_star1(&self) {
        self.basm.store_register(Register::from_short_star(Bytecode::Star1), INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_star10(&self) {
        self.basm.store_register(Register::from_short_star(Bytecode::Star10), INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_star11(&self) {
        self.basm.store_register(Register::from_short_star(Bytecode::Star11), INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_star12(&self) {
        self.basm.store_register(Register::from_short_star(Bytecode::Star12), INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_star13(&self) {
        self.basm.store_register(Register::from_short_star(Bytecode::Star13), INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_star14(&self) {
        self.basm.store_register(Register::from_short_star(Bytecode::Star14), INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_star15(&self) {
        self.basm.store_register(Register::from_short_star(Bytecode::Star15), INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_star2(&self) {
        self.basm.store_register(Register::from_short_star(Bytecode::Star2), INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_star3(&self) {
        self.basm.store_register(Register::from_short_star(Bytecode::Star3), INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_star4(&self) {
        self.basm.store_register(Register::from_short_star(Bytecode::Star4), INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_star5(&self) {
        self.basm.store_register(Register::from_short_star(Bytecode::Star5), INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_star6(&self) {
        self.basm.store_register(Register::from_short_star(Bytecode::Star6), INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_star7(&self) {
        self.basm.store_register(Register::from_short_star(Bytecode::Star7), INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_star8(&self) {
        self.basm.store_register(Register::from_short_star(Bytecode::Star8), INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_star9(&self) {
        self.basm.store_register(Register::from_short_star(Bytecode::Star9), INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_mov(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let scratch = scratch_scope.acquire_scratch();
        self.load_register(scratch, 0);
        self.store_register(1, scratch);
    }

    pub unsafe fn visit_get_named_property(&self) {
        if self.allow_sparkplug_plus {
            self.call_builtin_with_3_args::<{ builtin::LoadICUninitializedBaseline }, _, _, _, LoadBaselineDescriptor, 2, (), { LoadBaselineDescriptor::NO_CONTEXT }>(/* object */ self.register_operand(0), /* name */ self.constant::<Name>(1), self.feedback_slot_as_tagged(2)); // slot
        } else {
            self.call_builtin_with_3_args::<{ builtin::LoadICGenericBaseline }, _, _, _, LoadBaselineDescriptor, 2, (), { LoadBaselineDescriptor::NO_CONTEXT }>(/* object */ self.register_operand(0), /* name */ self.constant::<Name>(1), self.feedback_slot_as_tagged(2)); // slot
        }
    }

    pub unsafe fn visit_get_named_property_from_super(&self) {
        self.basm.load_prototype(
            LoadWithReceiverAndVectorDescriptor::lookup_start_object_register(),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
        self.call_builtin_with_4_args::<{ builtin::LoadSuperICBaseline }, _, _, _, _, LoadWithReceiverBaselineDescriptor, 1, 2, 3, (), (), { LoadWithReceiverBaselineDescriptor::NO_CONTEXT }>(/* object */ self.register_operand(0), /* lookup start */ LoadWithReceiverAndVectorDescriptor::lookup_start_object_register(), /* name */ self.constant::<Name>(1), self.feedback_slot_as_tagged(2)); // slot
    }

    pub unsafe fn visit_get_keyed_property(&self) {
        self.call_builtin_with_3_args::<{ builtin::KeyedLoadICBaseline }, _, _, _, KeyedLoadBaselineDescriptor, 2, (), { KeyedLoadBaselineDescriptor::NO_CONTEXT }>(/* object */ self.register_operand(0), /* key */ INTERPRETER_ACCUMULATOR_REGISTER, self.feedback_slot_as_tagged(1)); // slot
    }

    pub unsafe fn visit_get_enumerated_keyed_property(&self) {
        // DCHECK(v8_flags.enable_enumerated_keyed_access_bytecode);
        self.call_builtin_2::<{ builtin::EnumeratedKeyedLoadICBaseline }, _, _, _, _, EnumeratedKeyedLoadBaselineDescriptor, 2, 3, 0, ArgumentSettingHelper_2<EnumeratedKeyedLoadBaselineDescriptor, 4, TaggedTaggedIndex>, (), _, { EnumeratedKeyedLoadBaselineDescriptor::NO_CONTEXT }>(/* object */ self.register_operand(0), /* key */ INTERPRETER_ACCUMULATOR_REGISTER, /* enum index */ self.register_operand(1), /* cache type */ self.register_operand(2), self.feedback_slot_as_tagged(3)); // slot
    }

    pub unsafe fn visit_lda_module_variable(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let scratch = scratch_scope.acquire_scratch();
        self.basm.load_context(scratch);
        let cell_index = self.int(0);
        let depth = self.uint(1) as i32;
        self.basm.lda_module_variable(scratch, cell_index, depth as u32);
    }

    pub unsafe fn visit_sta_module_variable(&self) {
        let cell_index = self.int(0);
        if cell_index < 0 {
            // Not supported (probably never).
            self.call_runtime::<_, PushHelper<TaggedSmi>>(
                FunctionId::Abort,
                Smi::from_enum_abort_reason(AbortReason::UnsupportedModuleOperation),
            );
            self.basm.trap();
        }
        let value = WriteBarrierDescriptor::value_register();
        let scratch = WriteBarrierDescriptor::object_register();
        rt::dcheck!(!are_aliased(value, scratch, INTERPRETER_ACCUMULATOR_REGISTER));
        self.basm.move__2(value, INTERPRETER_ACCUMULATOR_REGISTER);
        self.basm.load_context(scratch);
        let depth = self.uint(1) as i32;
        self.basm.sta_module_variable(scratch, value, cell_index, depth as u32);
    }

    pub unsafe fn visit_get_private_field(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let context = scratch_scope.acquire_scratch();
        self.load_register(context, 0);
        self.basm.lda_context_slot_no_cell(
            context,
            self.context_slot(1),
            self.uint(2),
            CompressionMode::Default,
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
        self.call_builtin_with_3_args::<{ builtin::KeyedLoadICBaseline }, _, _, _, KeyedLoadBaselineDescriptor, 2, (), { KeyedLoadBaselineDescriptor::NO_CONTEXT }>(/* object */ self.register_operand(3), /* name */ INTERPRETER_ACCUMULATOR_REGISTER, self.feedback_slot_as_tagged(4)); // slot
    }

    pub unsafe fn visit_set_private_field(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let context = scratch_scope.acquire_scratch();
        self.load_register(context, 0);
        let reg = context;
        self.basm.lda_context_slot_no_cell(context, self.context_slot(1), self.uint(2), CompressionMode::Default, reg);
        self.call_builtin_with_4_args::<{ builtin::KeyedStoreICBaseline }, _, _, _, _, StoreBaselineDescriptor, 1, 2, 3, (), (), { StoreBaselineDescriptor::NO_CONTEXT }>(/* object */ self.register_operand(3), /* symbol */ reg, /* value */ INTERPRETER_ACCUMULATOR_REGISTER, self.feedback_slot_as_tagged(4)); // slot
    }

    pub unsafe fn visit_set_prototype_properties(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let feedback_array = scratch_scope.acquire_scratch();
        self.load_closure_feedback_array(feedback_array);
        // The object upon whose prototype boilerplate shall be applied
        // ObjectBoilerplateDescription whose properties will be merged in
        // to the above object
        // Array of feedback cells. Needed to instantiate
        // ShareFunctionInfo(s) from the boilerplate
        // Index of the feedback cell of the first ShareFunctionInfo. We
        // may assume all other SFI to be tightly packed.
        self.call_runtime_object_boilerplate_description(
            FunctionId::SetPrototypeProperties,
            INTERPRETER_ACCUMULATOR_REGISTER,
            self.constant::<ObjectBoilerplateDescription>(0),
            feedback_array,
            self.feedback_slot_as_smi(1),
        );
    }

    pub unsafe fn visit_set_named_property(&self) {
        // StoreIC is currently a base class for multiple property store operations
        // and contains mixed logic for named and keyed, set and define operations,
        // the paths are controlled by feedback.
        // TODO(v8:12548): refactor SetNamedIC as a subclass of StoreIC, which can be
        // called here.
        self.call_builtin_with_4_args::<{ builtin::StoreICBaseline }, _, _, _, _, StoreBaselineDescriptor, 1, 2, 3, (), (), { StoreBaselineDescriptor::NO_CONTEXT }>(/* object */ self.register_operand(0), /* name */ self.constant::<Name>(1), /* value */ INTERPRETER_ACCUMULATOR_REGISTER, self.feedback_slot_as_tagged(2)); // slot
    }

    pub unsafe fn visit_define_named_own_property(&self) {
        self.call_builtin_with_4_args::<{ builtin::DefineNamedOwnICBaseline }, _, _, _, _, StoreBaselineDescriptor, 1, 2, 3, (), (), { StoreBaselineDescriptor::NO_CONTEXT }>(/* object */ self.register_operand(0), /* name */ self.constant::<Name>(1), /* value */ INTERPRETER_ACCUMULATOR_REGISTER, self.feedback_slot_as_tagged(2)); // slot
    }

    pub unsafe fn visit_define_named_own_property_in_literal(&self) {
        self.call_builtin_with_4_args::<{ builtin::DefineNamedOwnInLiteralICBaseline }, _, _, _, _, StoreBaselineDescriptor, 1, 2, 3, (), (), { StoreBaselineDescriptor::NO_CONTEXT }>(/* object */ self.register_operand(0), /* name */ self.constant::<Name>(1), /* value */ INTERPRETER_ACCUMULATOR_REGISTER, self.feedback_slot_as_tagged(2)); // slot
    }

    pub unsafe fn visit_set_keyed_property(&self) {
        // KeyedStoreIC is currently a base class for multiple keyed property store
        // operations and contains mixed logic for set and define operations,
        // the paths are controlled by feedback.
        // TODO(v8:12548): refactor SetKeyedIC as a subclass of KeyedStoreIC, which
        // can be called here.
        self.call_builtin_with_4_args::<{ builtin::KeyedStoreICBaseline }, _, _, _, _, StoreBaselineDescriptor, 1, 2, 3, (), (), { StoreBaselineDescriptor::NO_CONTEXT }>(/* object */ self.register_operand(0), /* key */ self.register_operand(1), /* value */ INTERPRETER_ACCUMULATOR_REGISTER, self.feedback_slot_as_tagged(2)); // slot
    }

    pub unsafe fn visit_define_keyed_own_property(&self) {
        self.call_builtin_2::<{ builtin::DefineKeyedOwnICBaseline }, _, _, _, _, DefineKeyedOwnBaselineDescriptor, 2, 3, 4, (), (), _, { DefineKeyedOwnBaselineDescriptor::NO_CONTEXT }>(/* object */ self.register_operand(0), /* key */ self.register_operand(1), /* value */ INTERPRETER_ACCUMULATOR_REGISTER, /* flags */ self.flag8_as_smi(2), self.feedback_slot_as_tagged(3)); // slot
    }

    pub unsafe fn visit_sta_in_array_literal(&self) {
        self.call_builtin_with_4_args::<{ builtin::StoreInArrayLiteralICBaseline }, _, _, _, _, StoreBaselineDescriptor, 1, 2, 3, (), (), { StoreBaselineDescriptor::NO_CONTEXT }>(/* object */ self.register_operand(0), /* name */ self.register_operand(1), /* value */ INTERPRETER_ACCUMULATOR_REGISTER, self.feedback_slot_as_tagged(2)); // slot
    }

    pub unsafe fn visit_define_keyed_own_property_in_literal(&self) {
        // Here we should save the accumulator, since
        // define_keyed_own_property_in_literal doesn't write the accumulator, but
        // Runtime::DefineKeyedOwnPropertyInLiteral returns the value that we got
        // from the accumulator so this still works.
        self.call_runtime_register(
            FunctionId::DefineKeyedOwnPropertyInLiteral,
            /* object */ self.register_operand(0),
            /* name */ self.register_operand(1),
            /* value */ INTERPRETER_ACCUMULATOR_REGISTER,
            /* flags */ self.flag8_as_smi(2),
            /* feedback vector */ self.feedback_vector(),
            self.feedback_slot_as_tagged(3),
        ); // slot
    }

    pub unsafe fn visit_add(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitAddClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER)
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::Add_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::Add_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::Add_Number_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::String => {
                    self.call_builtin_with_3_args::<{ builtin::Add_String_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::Add_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::Add_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitAddClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitAddClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_add_string_constant_internalize(&self) {
        let flags = self.flag8(2) as u8;
        let as_variant = AddStringConstantAndInternalizeVariant::from_raw(flags);
        rt::dcheck!(matches!(
            as_variant,
            AddStringConstantAndInternalizeVariant::LhsIsStringConstant
                | AddStringConstantAndInternalizeVariant::RhsIsStringConstant
        ));
        if matches!(as_variant, AddStringConstantAndInternalizeVariant::LhsIsStringConstant) {
            self.call_builtin_with_3_args::<{ builtin::Add_LhsIsStringConstant_Internalize_Baseline }, _, _, _, BinaryOpBaselineDescriptor, 2, (), { BinaryOpBaselineDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, self.feedback_slot(1));
        } else {
            self.call_builtin_with_3_args::<{ builtin::Add_RhsIsStringConstant_Internalize_Baseline }, _, _, _, BinaryOpBaselineDescriptor, 2, (), { BinaryOpBaselineDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, self.feedback_slot(1));
        }
    }

    pub unsafe fn visit_sub(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitSubClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER)
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::Subtract_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::Subtract_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::Subtract_Number_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::Subtract_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::Subtract_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitSubClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitSubClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_mul(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitMulClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER)
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::Multiply_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::Multiply_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::Multiply_Number_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::Multiply_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::Multiply_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitMulClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitMulClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_div(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitDivClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER)
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::Divide_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::Divide_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::Divide_Number_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::Divide_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::Divide_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitDivClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitDivClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_mod(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitModClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER)
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::Modulus_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::Modulus_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::Modulus_Number_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::Modulus_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::Modulus_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitModClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitModClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_exp(&self) {
        self.build_exponentiate::<{ builtin::Exponentiate_Generic_Baseline }, _, _>(
            self.register_operand(0),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_bitwise_or(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitBitwiseOrClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER)
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseOr_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseOr_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseOr_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::BitwiseOr_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitBitwiseOrClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitBitwiseOrClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_bitwise_xor(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitBitwiseXorClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER)
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseXor_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseXor_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseXor_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::BitwiseXor_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitBitwiseXorClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitBitwiseXorClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_bitwise_and(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitBitwiseAndClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER)
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseAnd_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseAnd_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseAnd_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::BitwiseAnd_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitBitwiseAndClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitBitwiseAndClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_shift_left(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitShiftLeftClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER)
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftLeft_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftLeft_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftLeft_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::ShiftLeft_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitShiftLeftClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitShiftLeftClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_shift_right(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitShiftRightClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER)
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftRight_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftRight_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftRight_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::ShiftRight_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitShiftRightClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitShiftRightClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_shift_right_logical(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitShiftRightLogicalClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER)
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftRightLogical_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftRightLogical_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftRightLogical_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::ShiftRightLogical_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitShiftRightLogicalClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitShiftRightLogicalClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_add_smi(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitAddSmiClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0))
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::Add_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::Add_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::Add_Number_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::String => {
                    self.call_builtin_with_3_args::<{ builtin::Add_String_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::AddSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::AddSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitAddSmiClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitAddSmiClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        self.this_.try_emit_inline_smi_binary_operation_2::<{ Operation::Add as u8 }, { builtin::Add_SignedSmall_Baseline }, { builtin::AddSmi_Generic_Baseline }>(*self.feedback_type, *self.feedback_index_offset, lhs, rhs)
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_sub_smi(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitSubSmiClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0))
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::Subtract_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::Subtract_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::Subtract_Number_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::SubtractSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::SubtractSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitSubSmiClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitSubSmiClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        self.this_.try_emit_inline_smi_binary_operation_2::<{ Operation::Subtract as u8 }, { builtin::Subtract_SignedSmall_Baseline }, { builtin::SubtractSmi_Generic_Baseline }>(*self.feedback_type, *self.feedback_index_offset, lhs, rhs)
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_mul_smi(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitMulSmiClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0))
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::Multiply_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::Multiply_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::Multiply_Number_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::MultiplySmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::MultiplySmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitMulSmiClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitMulSmiClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_div_smi(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitDivSmiClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0))
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::Divide_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::Divide_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::Divide_Number_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::DivideSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::DivideSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitDivSmiClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitDivSmiClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_mod_smi(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitModSmiClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0))
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::Modulus_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::Modulus_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::Modulus_Number_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::ModulusSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::ModulusSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitModSmiClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitModSmiClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_exp_smi(&self) {
        self.build_exponentiate::<{ builtin::ExponentiateSmi_Generic_Baseline }, _, _>(
            INTERPRETER_ACCUMULATOR_REGISTER,
            self.int_as_smi(0),
        );
    }

    pub unsafe fn visit_bitwise_or_smi(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitBitwiseOrSmiClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0))
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseOr_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseOr_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseOrSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::BitwiseOrSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitBitwiseOrSmiClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitBitwiseOrSmiClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        self.this_.try_emit_inline_smi_binary_operation::<{ Operation::BitwiseOr as u8 }, { builtin::BitwiseOr_SignedSmall_Baseline }, { builtin::BitwiseOrSmi_Generic_Baseline }>(*self.feedback_type, *self.feedback_index_offset, lhs, rhs)
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_bitwise_xor_smi(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitBitwiseXorSmiClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0))
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseXor_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseXor_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseXorSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::BitwiseXorSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitBitwiseXorSmiClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitBitwiseXorSmiClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        self.this_.try_emit_inline_smi_binary_operation::<{ Operation::BitwiseXor as u8 }, { builtin::BitwiseXor_SignedSmall_Baseline }, { builtin::BitwiseXorSmi_Generic_Baseline }>(*self.feedback_type, *self.feedback_index_offset, lhs, rhs)
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_bitwise_and_smi(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitBitwiseAndSmiClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0))
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseAnd_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseAnd_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::BitwiseAndSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::BitwiseAndSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitBitwiseAndSmiClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitBitwiseAndSmiClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        self.this_.try_emit_inline_smi_binary_operation::<{ Operation::BitwiseAnd as u8 }, { builtin::BitwiseAnd_SignedSmall_Baseline }, { builtin::BitwiseAndSmi_Generic_Baseline }>(*self.feedback_type, *self.feedback_index_offset, lhs, rhs)
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_shift_left_smi(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitShiftLeftSmiClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0))
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftLeft_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftLeft_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftLeftSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::ShiftLeftSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitShiftLeftSmiClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitShiftLeftSmiClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_shift_right_smi(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitShiftRightSmiClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0))
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftRight_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftRight_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftRightSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::ShiftRightSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitShiftRightSmiClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitShiftRightSmiClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        self.this_.try_emit_inline_smi_binary_operation::<{ Operation::ShiftRight as u8 }, { builtin::ShiftRight_SignedSmall_Baseline }, { builtin::ShiftRightSmi_Generic_Baseline }>(*self.feedback_type, *self.feedback_index_offset, lhs, rhs)
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_shift_right_logical_smi(&self) {
        let mut feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (VisitShiftRightLogicalSmiClosure {
            this_: self.p(),
            feedback_type: feedback_type.p(),
            feedback_index_offset: feedback_index_offset.p(),
        })
        .call(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0))
        {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftRightLogical_None_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftRightLogical_SignedSmall_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::ShiftRightLogicalSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::ShiftRightLogicalSmi_Generic_Baseline }, _, _, _, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, (), { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.int_as_smi(0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitShiftRightLogicalSmiClosure {
    pub this_: Ptr<BaselineCompiler>,
    pub feedback_type: Ptr<BinaryOperationFeedbackType>,
    pub feedback_index_offset: Ptr<i32>,
}

impl VisitShiftRightLogicalSmiClosure {
    #[inline]
    pub unsafe fn call(&self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_inc(&self) {
        let feedback_index_offset = self.iterator().get_embedded_feedback_offset(UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if self.try_emit_inline_smi_unary::<{ Operation::Increment as u8 }, { builtin::Increment_SignedSmall_Baseline }, { builtin::Increment_Generic_Baseline }>(feedback_type, feedback_index_offset) {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_2_args::<{ builtin::Increment_None_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_2_args::<{ builtin::Increment_SignedSmall_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_2_args::<{ builtin::Increment_Generic_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_2_args::<{ builtin::Increment_Generic_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }

    pub unsafe fn visit_dec(&self) {
        let feedback_index_offset = self.iterator().get_embedded_feedback_offset(UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if self.try_emit_inline_smi_unary::<{ Operation::Decrement as u8 }, { builtin::Decrement_SignedSmall_Baseline }, { builtin::Decrement_Generic_Baseline }>(feedback_type, feedback_index_offset) {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_2_args::<{ builtin::Decrement_None_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_2_args::<{ builtin::Decrement_SignedSmall_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_2_args::<{ builtin::Decrement_Generic_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_2_args::<{ builtin::Decrement_Generic_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }

    pub unsafe fn visit_negate(&self) {
        let feedback_index_offset = self.iterator().get_embedded_feedback_offset(UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_2_args::<{ builtin::Negate_None_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_2_args::<{ builtin::Negate_SignedSmall_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::Number => {
                    self.call_builtin_with_2_args::<{ builtin::Negate_Number_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_2_args::<{ builtin::Negate_Generic_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_2_args::<{ builtin::Negate_Generic_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }

    pub unsafe fn visit_bitwise_not(&self) {
        let feedback_index_offset = self.iterator().get_embedded_feedback_offset(UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if self.allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    self.call_builtin_with_2_args::<{ builtin::BitwiseNot_None_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_2_args::<{ builtin::BitwiseNot_SignedSmall_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_2_args::<{ builtin::BitwiseNot_Generic_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_2_args::<{ builtin::BitwiseNot_Generic_Baseline }, _, _, UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, _, { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }

    pub unsafe fn visit_to_boolean_logical_not(&self) {
        self.select_boolean_constant(
            INTERPRETER_ACCUMULATOR_REGISTER,
            Ptr::to(
                &mut rt::scoped::<function_5<*const __policy_storage, *mut Label, u32>>(rt::function!(
                    move |if_true: Ptr<Label>, distance: LabelDistance| {
                        self.jump_if_to_boolean(false, if_true, distance);
                    }
                ))
                .0,
            ),
        );
    }

    pub unsafe fn visit_logical_not(&self) {
        self.select_boolean_constant(
            INTERPRETER_ACCUMULATOR_REGISTER,
            Ptr::to(
                &mut rt::scoped::<function_5<*const __policy_storage, *mut Label, u32>>(rt::function!(
                    move |if_true: Ptr<Label>, distance: LabelDistance| {
                        self.basm.jump_if_root(
                            INTERPRETER_ACCUMULATOR_REGISTER,
                            RootIndex::FalseValue,
                            if_true,
                            distance,
                        );
                    }
                ))
                .0,
            ),
        );
    }

    pub unsafe fn visit_type_of(&self) {
        self.call_builtin_with_2_args::<{ builtin::Typeof_Baseline }, _, _, UnaryOpBaselineDescriptor, 1, _, { UnaryOpBaselineDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.feedback_slot(0));
    }

    pub unsafe fn visit_delete_property_strict(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let scratch = scratch_scope.acquire_scratch();
        self.basm.move__2(scratch, INTERPRETER_ACCUMULATOR_REGISTER);
        self.call_builtin_with_3_args::<{ builtin::DeleteProperty }, _, _, _, DeletePropertyDescriptor, 2, (), { DeletePropertyDescriptor::NO_CONTEXT }>(self.register_operand(0), scratch, Smi::from_enum_language_mode(LanguageMode::Strict));
    }

    pub unsafe fn visit_delete_property_sloppy(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let scratch = scratch_scope.acquire_scratch();
        self.basm.move__2(scratch, INTERPRETER_ACCUMULATOR_REGISTER);
        self.call_builtin_with_3_args::<{ builtin::DeleteProperty }, _, _, _, DeletePropertyDescriptor, 2, (), { DeletePropertyDescriptor::NO_CONTEXT }>(self.register_operand(0), scratch, Smi::from_enum_language_mode(LanguageMode::Sloppy));
    }

    pub unsafe fn visit_get_super_constructor(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let prototype = scratch_scope.acquire_scratch();
        self.basm.load_prototype(prototype, INTERPRETER_ACCUMULATOR_REGISTER);
        self.store_register(0, prototype);
    }

    pub unsafe fn visit_find_non_default_constructor_or_construct(&self) {
        rt::object!(accumulator_scope = SaveAccumulatorScope::construct(self.p(), self.basm.p()));
        self.call_builtin_with_2_args::<{ builtin::FindNonDefaultConstructorOrConstruct }, _, _, FindNonDefaultConstructorOrConstructDescriptor, _, ArgumentSettingHelper_2<FindNonDefaultConstructorOrConstructDescriptor, 1, Register>, { NO_CONTEXT }>(self.register_operand(0), self.register_operand(1));
        self.store_register_pair(2, RETURN_REGISTER0, RETURN_REGISTER1);
    }

    pub unsafe fn visit_call_any_receiver(&self) {
        let args = self.iterator().get_register_list_operand(1);
        let arg_count = args.register_count() as u32;
        self.build_call::<_, { builtin::Call_ReceiverIsAny_Baseline_Compact }, { builtin::Call_ReceiverIsAny_Baseline }>(self.feedback_slot(3), arg_count, args);
    }

    pub unsafe fn visit_call_property(&self) {
        let args = self.iterator().get_register_list_operand(1);
        let arg_count = args.register_count() as u32;
        self.build_call::<_, { builtin::Call_ReceiverIsNotNullOrUndefined_Baseline_Compact }, { builtin::Call_ReceiverIsNotNullOrUndefined_Baseline }>(self.feedback_slot(3), arg_count, args);
    }

    pub unsafe fn visit_call_property0(&self) {
        self.build_call::<_, { builtin::Call_ReceiverIsNotNullOrUndefined_Baseline_Compact }, { builtin::Call_ReceiverIsNotNullOrUndefined_Baseline }>(self.feedback_slot(2), js_parameter_count(0) as u32, self.register_operand(1));
    }

    pub unsafe fn visit_call_property1(&self) {
        self.build_call_2::<_, _, _, { builtin::Call_ReceiverIsNotNullOrUndefined_Baseline_Compact }, { builtin::Call_ReceiverIsNotNullOrUndefined_Baseline }>(self.feedback_slot(3), js_parameter_count(1) as u32, self.register_operand(1), self.register_operand(2));
    }

    pub unsafe fn visit_call_property2(&self) {
        self.build_call_register::<_, { builtin::Call_ReceiverIsNotNullOrUndefined_Baseline_Compact }, { builtin::Call_ReceiverIsNotNullOrUndefined_Baseline }>(self.feedback_slot(4), js_parameter_count(2) as u32, self.register_operand(1), self.register_operand(2), self.register_operand(3));
    }

    pub unsafe fn visit_call_undefined_receiver(&self) {
        let args = self.iterator().get_register_list_operand(1);
        let arg_count = js_parameter_count(args.register_count()) as u32;
        self.build_call_2::<_, _, PushHelperRegisterList, { builtin::Call_ReceiverIsNullOrUndefined_Baseline_Compact }, { builtin::Call_ReceiverIsNullOrUndefined_Baseline }>(self.feedback_slot(3), arg_count, RootIndex::UndefinedValue, args);
    }

    pub unsafe fn visit_call_undefined_receiver0(&self) {
        self.build_call::<_, { builtin::Call_ReceiverIsNullOrUndefined_Baseline_Compact }, { builtin::Call_ReceiverIsNullOrUndefined_Baseline }>(self.feedback_slot(1), js_parameter_count(0) as u32, RootIndex::UndefinedValue);
    }

    pub unsafe fn visit_call_undefined_receiver1(&self) {
        self.build_call_2::<_, _, PushHelper<Register>, { builtin::Call_ReceiverIsNullOrUndefined_Baseline_Compact }, { builtin::Call_ReceiverIsNullOrUndefined_Baseline }>(self.feedback_slot(2), js_parameter_count(1) as u32, RootIndex::UndefinedValue, self.register_operand(1));
    }

    pub unsafe fn visit_call_undefined_receiver2(&self) {
        self.build_call_register::<_, { builtin::Call_ReceiverIsNullOrUndefined_Baseline_Compact }, { builtin::Call_ReceiverIsNullOrUndefined_Baseline }>(self.feedback_slot(3), js_parameter_count(2) as u32, RootIndex::UndefinedValue, self.register_operand(1), self.register_operand(2));
    }

    pub unsafe fn visit_call_with_spread(&self) {
        let mut args = self.iterator().get_register_list_operand(1);
        // Do not push the spread argument
        let spread_register = args.last_register();
        args = args.truncate(args.register_count().wrapping_sub(1));
        let arg_count = args.register_count() as u32;
        self.call_builtin_2::<{ builtin::CallWithSpread_Baseline }, _, _, _, _, CallWithSpreadBaselineDescriptor, 3, { CallWithSpreadBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 }, _, ArgumentSettingHelperCallWithSpreadBaselineDescriptor2, ArgumentSettingHelper_3<CallWithSpreadBaselineDescriptor, 4, RegisterList>, (), { CallWithSpreadBaselineDescriptor::NO_CONTEXT }>(/* kFunction */ self.register_operand(0), /* ActualArgumentsCount */ arg_count, /* Spread */ spread_register, /* kSlot */ self.feedback_slot(3), args);
    }

    pub unsafe fn visit_call_runtime(&self) {
        self.call_runtime::<_, PushHelperRegisterList>(
            self.iterator().get_runtime_id_operand(0),
            self.iterator().get_register_list_operand(1),
        );
    }

    pub unsafe fn visit_call_runtime_for_pair(&self) {
        let builtin = self.iterator().get_runtime_id_operand(0);
        match builtin {
            FunctionId::LoadLookupSlotForCall => {
                // TODO(olivf) Once we have more builtins to support here we should find
                // out how to do this generically.
                let in_ = self.iterator().get_register_list_operand(1);
                let out = self.iterator().get_register_pair_operand(3);
                rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
                let out_reg = scratch_scope.acquire_scratch();
                self.basm.register_frame_address(out.first, out_reg);
                rt::dcheck!(in_.register_count() == 1);
                self.call_runtime_3(FunctionId::LoadLookupSlotForCall_Baseline, in_.first_register(), out_reg);
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn visit_call_js_runtime(&self) {
        let args = self.iterator().get_register_list_operand(1);
        let arg_count = js_parameter_count(args.register_count()) as u32;
        // Load context for load_native_context_slot.
        self.basm.load_context(CONTEXT_REGISTER);
        self.basm.load_native_context_slot(
            JAVA_SCRIPT_CALL_TARGET_REGISTER,
            self.iterator().get_native_context_index_operand(0),
        );
        self.call_builtin_with_4_args::<{ builtin::Call_ReceiverIsNullOrUndefined }, _, _, _, _, CallTrampolineDescriptor, 1, { CallTrampolineDescriptor::STACK_ARGUMENT_ORDER as i32 }, 0, ArgumentSettingHelperNoIsRegister<CallTrampolineDescriptor, 2, RootIndex, RegisterList>, PushHelperRegisterList, { NO_CONTEXT }>(/* kFunction */ JAVA_SCRIPT_CALL_TARGET_REGISTER, /* ActualArgumentsCount */ arg_count, /* kReceiver */ RootIndex::UndefinedValue, args);
    }

    pub unsafe fn visit_invoke_intrinsic(&self) {
        let intrinsic_id = self.iterator().get_intrinsic_id_operand(0);
        let args = self.iterator().get_register_list_operand(1);
        match intrinsic_id {
            FunctionId::InlineAsyncFunctionAwait => {
                self.visit_intrinsic_async_function_await(args);
            }
            FunctionId::InlineAsyncFunctionEnter => {
                self.visit_intrinsic_async_function_enter(args);
            }
            FunctionId::InlineAsyncFunctionReject => {
                self.visit_intrinsic_async_function_reject(args);
            }
            FunctionId::InlineAsyncFunctionResolve => {
                self.visit_intrinsic_async_function_resolve(args);
            }
            FunctionId::InlineAsyncGeneratorAwait => {
                self.visit_intrinsic_async_generator_await(args);
            }
            FunctionId::InlineAsyncGeneratorReject => {
                self.visit_intrinsic_async_generator_reject(args);
            }
            FunctionId::InlineAsyncGeneratorResolve => {
                self.visit_intrinsic_async_generator_resolve(args);
            }
            FunctionId::InlineAsyncGeneratorYieldWithAwait => {
                self.visit_intrinsic_async_generator_yield_with_await(args);
            }
            FunctionId::InlineCreateJSGeneratorObject => {
                self.visit_intrinsic_create_js_generator_object(args);
            }
            FunctionId::InlineGeneratorGetResumeMode => {
                self.visit_intrinsic_generator_get_resume_mode(args);
            }
            FunctionId::InlineGeneratorClose => {
                self.visit_intrinsic_generator_close(args);
            }
            FunctionId::InlineGetImportMetaObject => {
                self.visit_intrinsic_get_import_meta_object(args);
            }
            FunctionId::InlineCopyDataProperties => {
                self.visit_intrinsic_copy_data_properties(args);
            }
            FunctionId::InlineCopyDataPropertiesWithExcludedPropertiesOnStack => {
                self.visit_intrinsic_copy_data_properties_with_excluded_properties_on_stack(args);
            }
            FunctionId::InlineCreateIterResultObject => {
                self.visit_intrinsic_create_iter_result_object(args);
            }
            FunctionId::InlineGeneratorYieldResult => {
                self.visit_intrinsic_generator_yield_result(args);
            }
            FunctionId::InlineCreateAsyncFromSyncIterator => {
                self.visit_intrinsic_create_async_from_sync_iterator(args);
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn visit_intrinsic_copy_data_properties(&self, args: RegisterList) {
        self.call_builtin_with_arg::<{ builtin::CopyDataProperties }, _, ArgumentSettingHelper0<CopyDataPropertiesDescriptor>, { CopyDataPropertiesDescriptor::MAX_REGISTER_PARAMS }, CopyDataPropertiesDescriptor, { CopyDataPropertiesDescriptor::NO_CONTEXT }>(args);
    }

    pub unsafe fn visit_intrinsic_copy_data_properties_with_excluded_properties_on_stack(&self, args: RegisterList) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let rscratch = scratch_scope.acquire_scratch();
        // Use an offset from args[0] instead of args[1] to pass a valid "end of"
        // pointer in the case where args.register_count() == 1.
        self.basm.register_frame_address(Register::new(args.index(0).index().wrapping_add(1)), rscratch);
        self.call_builtin_with_3_args::<{ builtin::CopyDataPropertiesWithExcludedPropertiesOnStack }, _, _, _, CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor, 2, (), { NO_CONTEXT }>(args.index(0), args.register_count().wrapping_sub(1), rscratch);
    }

    pub unsafe fn visit_intrinsic_create_iter_result_object(&self, args: RegisterList) {
        self.call_builtin_with_arg::<{ builtin::CreateIterResultObject }, _, ArgumentSettingHelper0<CreateIterResultObjectDescriptor>, { CreateIterResultObjectDescriptor::MAX_REGISTER_PARAMS }, CreateIterResultObjectDescriptor, { CreateIterResultObjectDescriptor::NO_CONTEXT }>(args);
    }

    pub unsafe fn visit_intrinsic_create_async_from_sync_iterator(&self, args: RegisterList) {
        self.call_builtin_with_arg::<{ builtin::CreateAsyncFromSyncIteratorBaseline }, _, ArgumentSettingHelper_2<CreateAsyncFromSyncIteratorBaselineDescriptor, 0, Register>, _, CreateAsyncFromSyncIteratorBaselineDescriptor, { CreateAsyncFromSyncIteratorBaselineDescriptor::NO_CONTEXT }>(args.index(0));
    }

    pub unsafe fn visit_intrinsic_create_js_generator_object(&self, args: RegisterList) {
        self.call_builtin_with_arg::<{ builtin::CreateGeneratorObject }, _, ArgumentSettingHelper0<CreateGeneratorObjectDescriptor>, { CreateGeneratorObjectDescriptor::MAX_REGISTER_PARAMS }, CreateGeneratorObjectDescriptor, { CreateGeneratorObjectDescriptor::NO_CONTEXT }>(args);
    }

    pub unsafe fn visit_intrinsic_generator_get_resume_mode(&self, args: RegisterList) {
        self.basm.load_register(INTERPRETER_ACCUMULATOR_REGISTER, args.index(0));
        self.basm.load_tagged_field(
            INTERPRETER_ACCUMULATOR_REGISTER,
            INTERPRETER_ACCUMULATOR_REGISTER,
            offset_of!(JSGeneratorObject, resume_mode) as i32,
        );
    }

    pub unsafe fn visit_intrinsic_generator_close(&self, args: RegisterList) {
        self.basm.load_register(INTERPRETER_ACCUMULATOR_REGISTER, args.index(0));
        self.basm.store_tagged_signed_field(
            INTERPRETER_ACCUMULATOR_REGISTER,
            offset_of!(JSGeneratorObject, continuation) as i32,
            Smi::from_int(JSGeneratorObject::GENERATOR_CLOSED),
        );
        self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::UndefinedValue);
    }

    pub unsafe fn visit_intrinsic_get_import_meta_object(&self, args: RegisterList) {
        self.call_builtin::<{ builtin::GetImportMetaObjectBaseline }, GetImportMetaObjectBaselineDescriptor, { GetImportMetaObjectBaselineDescriptor::NO_CONTEXT }>();
    }

    pub unsafe fn visit_intrinsic_async_function_await(&self, args: RegisterList) {
        self.call_builtin_with_arg::<{ builtin::AsyncFunctionAwait }, _, ArgumentSettingHelper0<AsyncFunctionAwaitDescriptor>, { AsyncFunctionAwaitDescriptor::MAX_REGISTER_PARAMS }, AsyncFunctionAwaitDescriptor, { AsyncFunctionAwaitDescriptor::NO_CONTEXT }>(args);
    }

    pub unsafe fn visit_intrinsic_async_function_enter(&self, args: RegisterList) {
        self.call_builtin_with_arg::<{ builtin::AsyncFunctionEnter }, _, ArgumentSettingHelper0<AsyncFunctionEnterDescriptor>, { AsyncFunctionEnterDescriptor::MAX_REGISTER_PARAMS }, AsyncFunctionEnterDescriptor, { AsyncFunctionEnterDescriptor::NO_CONTEXT }>(args);
    }

    pub unsafe fn visit_intrinsic_async_function_reject(&self, args: RegisterList) {
        self.call_builtin_with_arg::<{ builtin::AsyncFunctionReject }, _, ArgumentSettingHelper0<AsyncFunctionRejectDescriptor>, { AsyncFunctionRejectDescriptor::MAX_REGISTER_PARAMS }, AsyncFunctionRejectDescriptor, { AsyncFunctionRejectDescriptor::NO_CONTEXT }>(args);
    }

    pub unsafe fn visit_intrinsic_async_function_resolve(&self, args: RegisterList) {
        self.call_builtin_with_arg::<{ builtin::AsyncFunctionResolve }, _, ArgumentSettingHelper0<AsyncFunctionResolveDescriptor>, { AsyncFunctionResolveDescriptor::MAX_REGISTER_PARAMS }, AsyncFunctionResolveDescriptor, { AsyncFunctionResolveDescriptor::NO_CONTEXT }>(args);
    }

    pub unsafe fn visit_intrinsic_generator_yield_result(&self, args: RegisterList) {
        let generator = WriteBarrierDescriptor::object_register();
        // DCHECK(!are_aliased(generator, INTERPRETER_ACCUMULATOR_REGISTER));
        let mut allocate = Label::new();
        let mut done = Label::new();
        self.basm.load_register(generator, args.index(1)); // generator
        // Check whether the caller asked to skip result allocation
        // (resume_mode == NextTrySkipAlloc).
        self.basm.load_tagged_field(
            INTERPRETER_ACCUMULATOR_REGISTER,
            generator,
            offset_of!(JSGeneratorObject, resume_mode) as i32,
        );
        self.basm.jump_if_smi_condition(
            Condition::NOT_EQUAL,
            INTERPRETER_ACCUMULATOR_REGISTER,
            Smi::from_int(ResumeMode::NextTrySkipAlloc as i32),
            allocate.p(),
            LabelDistance::Far,
        );
        // Skip allocation: ack handshake and return bare value.
        self.basm.store_tagged_signed_field(
            generator,
            offset_of!(JSGeneratorObject, resume_mode) as i32,
            Smi::from_int(ResumeMode::NextAllocSkipped as i32),
        );
        self.basm.load_register(INTERPRETER_ACCUMULATOR_REGISTER, args.index(0)); // value
        self.basm.jump(done.p(), LabelDistance::Far);
        self.basm.bind(allocate.p());
        self.call_builtin_with_2_args::<{ builtin::CreateIterResultObject }, _, _, CreateIterResultObjectDescriptor, _, ArgumentSettingHelper_2<CreateIterResultObjectDescriptor, 1, RootIndex>, { CreateIterResultObjectDescriptor::NO_CONTEXT }>(args.index(0), RootIndex::FalseValue);
        self.basm.bind(done.p());
    }

    pub unsafe fn visit_intrinsic_async_generator_await(&self, args: RegisterList) {
        self.call_builtin_with_arg::<{ builtin::AsyncGeneratorAwait }, _, ArgumentSettingHelper0<AsyncGeneratorAwaitDescriptor>, { AsyncGeneratorAwaitDescriptor::MAX_REGISTER_PARAMS }, AsyncGeneratorAwaitDescriptor, { AsyncGeneratorAwaitDescriptor::NO_CONTEXT }>(args);
    }

    pub unsafe fn visit_intrinsic_async_generator_reject(&self, args: RegisterList) {
        self.call_builtin_with_arg::<{ builtin::AsyncGeneratorReject }, _, ArgumentSettingHelper0<AsyncGeneratorRejectDescriptor>, { AsyncGeneratorRejectDescriptor::MAX_REGISTER_PARAMS }, AsyncGeneratorRejectDescriptor, { AsyncGeneratorRejectDescriptor::NO_CONTEXT }>(args);
    }

    pub unsafe fn visit_intrinsic_async_generator_resolve(&self, args: RegisterList) {
        self.call_builtin_with_arg::<{ builtin::AsyncGeneratorResolve }, _, ArgumentSettingHelper0<AsyncGeneratorResolveDescriptor>, { AsyncGeneratorResolveDescriptor::MAX_REGISTER_PARAMS }, AsyncGeneratorResolveDescriptor, { AsyncGeneratorResolveDescriptor::NO_CONTEXT }>(args);
    }

    pub unsafe fn visit_intrinsic_async_generator_yield_with_await(&self, args: RegisterList) {
        self.call_builtin_with_arg::<{ builtin::AsyncGeneratorYieldWithAwait }, _, ArgumentSettingHelper0<AsyncGeneratorYieldWithAwaitDescriptor>, { AsyncGeneratorYieldWithAwaitDescriptor::MAX_REGISTER_PARAMS }, AsyncGeneratorYieldWithAwaitDescriptor, { AsyncGeneratorYieldWithAwaitDescriptor::NO_CONTEXT }>(args);
    }

    pub unsafe fn visit_construct(&self) {
        let args = self.iterator().get_register_list_operand(1);
        let arg_count = js_parameter_count(args.register_count()) as u32;
        self.call_builtin_with_6_args::<{ builtin::Construct_Baseline }, _, _, _, _, _, _, ConstructBaselineDescriptor, { ConstructBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 }, 0, ArgumentSettingHelperConstructBaselineDescriptor3, ArgumentSettingHelperNoIsRegister<ConstructBaselineDescriptor, 4, RootIndex, RegisterList>, PushHelperRegisterList, { ConstructBaselineDescriptor::NO_CONTEXT }>(/* kFunction */ self.register_operand(0), /* NewTarget */ INTERPRETER_ACCUMULATOR_REGISTER, /* ActualArgumentsCount */ arg_count, /* kSlot */ self.feedback_slot(3), /* kReceiver */ RootIndex::UndefinedValue, args);
    }

    pub unsafe fn visit_construct_with_spread(&self) {
        let mut args = self.iterator().get_register_list_operand(1);
        // Do not push the spread argument
        let spread_register = args.last_register();
        args = args.truncate(args.register_count().wrapping_sub(1));
        let arg_count = js_parameter_count(args.register_count()) as u32;
        let new_target = StaticCallInterfaceDescriptor::<ConstructWithSpreadBaselineDescriptor>::get_register_parameter(
            ConstructWithSpreadBaselineDescriptorParameterIndices::NewTarget as i32,
        );
        self.basm.move__2(new_target, INTERPRETER_ACCUMULATOR_REGISTER);
        self.call_builtin_register(
            /* kFunction */ self.register_operand(0),
            /* NewTarget */ new_target,
            /* ActualArgumentsCount */ arg_count,
            /* Spread */ spread_register,
            /* kSlot */ self.feedback_slot_as_tagged(3),
            /* kReceiver */ RootIndex::UndefinedValue,
            args,
        );
    }

    pub unsafe fn visit_construct_forward_all_args(&self) {
        let new_target =
            StaticCallInterfaceDescriptor::<ConstructForwardAllArgsBaselineDescriptor>::get_register_parameter(
                ConstructForwardAllArgsBaselineDescriptorParameterIndices::NewTarget as i32,
            );
        self.basm.move__2(new_target, INTERPRETER_ACCUMULATOR_REGISTER);
        self.call_builtin_with_3_args::<{ builtin::ConstructForwardAllArgs_Baseline }, _, _, _, ConstructForwardAllArgsBaselineDescriptor, 2, (), { NO_CONTEXT }>(/* kFunction */ self.register_operand(0), /* NewTarget */ new_target, self.feedback_slot_as_tagged(1)); // kSlot
    }

    pub unsafe fn get_compare_branch_candidate(&self) -> optional_3<CompareBranchCandidate> {
        if FlagValues::SLOW_DEBUG_CODE.to_value() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let no_gc = DisallowGarbageCollection::new();
        rt::object!(BytecodeArrayIterator, mut next_iterator = (*self.iterator()).clone(no_gc));
        next_iterator.advance();
        match next_iterator.current_bytecode() {
            Bytecode::JumpIfTrue | Bytecode::JumpIfTrueConstant => optional_3::from_value(CompareBranchCandidate {
                true_offset: next_iterator.get_jump_target_offset(),
                false_offset: next_iterator.next_offset(),
            }),
            Bytecode::JumpIfFalse | Bytecode::JumpIfFalseConstant => optional_3::from_value(CompareBranchCandidate {
                true_offset: next_iterator.next_offset(),
                false_offset: next_iterator.get_jump_target_offset(),
            }),
            _ => optional_3::<CompareBranchCandidate>::from_nullopt_t(NULLOPT),
        }
    }
}

pub trait Call: Sized {
    unsafe fn call(&self, true_target: Ptr<Label>, distance: LabelDistance);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryEmitInlineSmiCompareClosure_2<const OPERATION: u8, const SMI_BUILTIN: i32, const GENERIC_BUILTIN: i32> {
    pub this_: Ptr<BaselineCompiler>,
    pub lhs: Ptr<register_x64::Register>,
    pub slow: Ptr<Label>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryEmitInlineSmiCompareClosure<const OPERATION: u8, const SMI_BUILTIN: i32, const GENERIC_BUILTIN: i32> {
    pub this_: Ptr<BaselineCompiler>,
    pub lhs: Ptr<register_x64::Register>,
}

impl<const OPERATION: u8, const SMI_BUILTIN: i32, const GENERIC_BUILTIN: i32>
    TryEmitInlineSmiCompareClosure_2<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>
{
    #[inline]
    pub unsafe fn call(&self, true_target: Ptr<Label>, distance: LabelDistance) {
        self.this_.basm.jump_if_tagged(
            Condition::EQUAL,
            *self.lhs,
            INTERPRETER_ACCUMULATOR_REGISTER,
            true_target,
            distance,
        );
        // Neither path writes the boolean result before this check, so the
        // accumulator still holds the rhs on the path to `slow`.
        self.this_.basm.jump_if_not_smi(INTERPRETER_ACCUMULATOR_REGISTER, self.slow, LabelDistance::Near);
    }
}

impl<const OPERATION: u8, const SMI_BUILTIN: i32, const GENERIC_BUILTIN: i32>
    TryEmitInlineSmiCompareClosure<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>
{
    #[inline]
    pub unsafe fn call_2<const N: i32>(&self, true_target: Ptr<Label>, distance: LabelDistance) {
        self.this_.basm.jump_if_tagged(
            Condition::from_raw(N),
            INTERPRETER_ACCUMULATOR_REGISTER,
            *self.lhs,
            true_target,
            distance,
        );
    }

    #[inline]
    pub unsafe fn call<const N: i32>(&self, true_target: Ptr<Label>, distance: LabelDistance) {
        self.this_.basm.jump_if_tagged(
            Condition::from_raw(N),
            *self.lhs,
            INTERPRETER_ACCUMULATOR_REGISTER,
            true_target,
            distance,
        );
    }
}

rt::forward!(TryEmitInlineSmiCompareClosure<{ Operation::GreaterThan as u8 }, { builtin::GreaterThan_SignedSmall_Baseline }, { builtin::GreaterThan_Generic_Baseline }> as Call: call(&self, true_target: Ptr<Label>, distance: LabelDistance) = Self::call_2::<{ Condition::LESS_THAN as i32 }>);
rt::forward!(TryEmitInlineSmiCompareClosure<{ Operation::GreaterThanOrEqual as u8 }, { builtin::GreaterThanOrEqual_SignedSmall_Baseline }, { builtin::GreaterThanOrEqual_Generic_Baseline }> as Call: call(&self, true_target: Ptr<Label>, distance: LabelDistance) = Self::call_2::<{ Condition::LESS_THAN_EQUAL as i32 }>);
rt::forward!(TryEmitInlineSmiCompareClosure<{ Operation::LessThan as u8 }, { builtin::LessThan_SignedSmall_Baseline }, { builtin::LessThan_Generic_Baseline }> as Call: call(&self, true_target: Ptr<Label>, distance: LabelDistance) = Self::call::<{ Condition::LESS_THAN as i32 }>);
rt::forward!(TryEmitInlineSmiCompareClosure<{ Operation::LessThanOrEqual as u8 }, { builtin::LessThanOrEqual_SignedSmall_Baseline }, { builtin::LessThanOrEqual_Generic_Baseline }> as Call: call(&self, true_target: Ptr<Label>, distance: LabelDistance) = Self::call::<{ Condition::LESS_THAN_EQUAL as i32 }>);

impl BaselineCompiler {
    pub unsafe fn visit_test_equal(&self) {
        let feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let feedback_type = CompareOperationFeedback::decode_type_index(CompareOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if self.try_emit_inline_smi_compare_2::<{ Operation::Equal as u8 }, { builtin::Equal_SignedSmall_Baseline }, { builtin::Equal_Generic_Baseline }>(feedback_type, feedback_index_offset) {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                CompareOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::Equal_None_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::Equal_SignedSmall_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::Equal_Number_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::InternalizedString => {
                    self.call_builtin_with_3_args::<{ builtin::Equal_InternalizedString_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::String => {
                    self.call_builtin_with_3_args::<{ builtin::Equal_String_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::Receiver => {
                    self.call_builtin_with_3_args::<{ builtin::Equal_Receiver_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::Any => {
                    self.call_builtin_with_3_args::<{ builtin::Equal_Any_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::Equal_Generic_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::Equal_Generic_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }

    pub unsafe fn visit_test_equal_strict(&self) {
        let feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let feedback_type = CompareOperationFeedback::decode_type_index(CompareOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if self.try_emit_inline_smi_compare_2::<{ Operation::StrictEqual as u8 }, { builtin::StrictEqual_SignedSmall_Baseline }, { builtin::StrictEqual_Generic_Baseline }>(feedback_type, feedback_index_offset) {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                CompareOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::StrictEqual_None_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::StrictEqual_SignedSmall_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::StrictEqual_Number_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::InternalizedString => {
                    self.call_builtin_with_3_args::<{ builtin::StrictEqual_InternalizedString_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::String => {
                    self.call_builtin_with_3_args::<{ builtin::StrictEqual_String_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::Receiver => {
                    self.call_builtin_with_3_args::<{ builtin::StrictEqual_Receiver_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::Any => {
                    self.call_builtin_with_3_args::<{ builtin::StrictEqual_Any_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::Symbol => {
                    self.call_builtin_with_3_args::<{ builtin::StrictEqual_Symbol_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::StrictEqual_Generic_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::StrictEqual_Generic_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }

    pub unsafe fn visit_test_less_than(&self) {
        let feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let feedback_type = CompareOperationFeedback::decode_type_index(CompareOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if self.try_emit_inline_smi_compare::<{ Operation::LessThan as u8 }, { builtin::LessThan_SignedSmall_Baseline }, { builtin::LessThan_Generic_Baseline }>(feedback_type, feedback_index_offset) {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                CompareOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::LessThan_None_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::LessThan_SignedSmall_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::LessThan_Number_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::LessThan_Generic_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::LessThan_Generic_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }

    pub unsafe fn visit_test_greater_than(&self) {
        let feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let feedback_type = CompareOperationFeedback::decode_type_index(CompareOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if self.try_emit_inline_smi_compare::<{ Operation::GreaterThan as u8 }, { builtin::GreaterThan_SignedSmall_Baseline }, { builtin::GreaterThan_Generic_Baseline }>(feedback_type, feedback_index_offset) {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                CompareOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::GreaterThan_None_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::GreaterThan_SignedSmall_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::GreaterThan_Number_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::GreaterThan_Generic_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::GreaterThan_Generic_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }

    pub unsafe fn visit_test_less_than_or_equal(&self) {
        let feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let feedback_type = CompareOperationFeedback::decode_type_index(CompareOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if self.try_emit_inline_smi_compare::<{ Operation::LessThanOrEqual as u8 }, { builtin::LessThanOrEqual_SignedSmall_Baseline }, { builtin::LessThanOrEqual_Generic_Baseline }>(feedback_type, feedback_index_offset) {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                CompareOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::LessThanOrEqual_None_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::LessThanOrEqual_SignedSmall_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::LessThanOrEqual_Number_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::LessThanOrEqual_Generic_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::LessThanOrEqual_Generic_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }

    pub unsafe fn visit_test_greater_than_or_equal(&self) {
        let feedback_index_offset = self.iterator().get_embedded_feedback_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let feedback_type = CompareOperationFeedback::decode_type_index(CompareOperationFeedbackTypeIndex::from_raw(
            self.embedded_feedback(EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if self.try_emit_inline_smi_compare::<{ Operation::GreaterThanOrEqual as u8 }, { builtin::GreaterThanOrEqual_SignedSmall_Baseline }, { builtin::GreaterThanOrEqual_Generic_Baseline }>(feedback_type, feedback_index_offset) {
            return;
        }
        if self.allow_sparkplug_plus {
            match feedback_type {
                CompareOperationFeedbackType::None => {
                    self.call_builtin_with_3_args::<{ builtin::GreaterThanOrEqual_None_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::SignedSmall => {
                    self.call_builtin_with_3_args::<{ builtin::GreaterThanOrEqual_SignedSmall_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                CompareOperationFeedbackType::Number => {
                    self.call_builtin_with_3_args::<{ builtin::GreaterThanOrEqual_Number_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    self.call_builtin_with_3_args::<{ builtin::GreaterThanOrEqual_Generic_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            self.call_builtin_with_3_args::<{ builtin::GreaterThanOrEqual_Generic_Baseline }, _, _, _, CompareWithEmbeddedFeedbackOffsetDescriptor, 2, (), { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT }>(self.register_operand(0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }

    pub unsafe fn visit_test_reference_equal(&self) {
        self.select_boolean_constant(
            INTERPRETER_ACCUMULATOR_REGISTER,
            Ptr::to(
                &mut rt::scoped::<function_5<*const __policy_storage, *mut Label, u32>>(rt::function!(
                    move |is_true: Ptr<Label>, distance: LabelDistance| {
                        self.basm.jump_if_tagged_operand_operand(
                            Condition::EQUAL,
                            BaselineAssembler::register_frame_operand(self.register_operand(0)),
                            INTERPRETER_ACCUMULATOR_REGISTER,
                            is_true,
                            distance,
                        );
                    }
                ))
                .0,
            ),
        );
    }

    pub unsafe fn visit_test_instance_of(&self) {
        let callable = StaticCallInterfaceDescriptor::<CompareBaselineDescriptor>::get_register_parameter_i32_4(
            CompareBaselineDescriptorParameterIndices::Right as i32,
        );
        self.basm.move__2(callable, INTERPRETER_ACCUMULATOR_REGISTER);
        self.call_builtin_with_3_args::<{ builtin::InstanceOf_Baseline }, _, _, _, CompareBaselineDescriptor, 2, (), { CompareBaselineDescriptor::NO_CONTEXT }>(/* object */ self.register_operand(0), /* callable */ callable, self.feedback_slot(1)); // slot
    }

    pub unsafe fn visit_test_in(&self) {
        self.call_builtin_with_3_args::<{ builtin::KeyedHasICBaseline }, _, _, _, KeyedHasICBaselineDescriptor, 0, ArgumentSettingHelper_2<KeyedHasICBaselineDescriptor, 2, TaggedTaggedIndex>, { KeyedHasICBaselineDescriptor::NO_CONTEXT }>(/* object */ INTERPRETER_ACCUMULATOR_REGISTER, /* name */ self.register_operand(0), self.feedback_slot_as_tagged(1)); // slot
    }

    pub unsafe fn visit_test_undetectable(&self) {
        let mut done = Label::new();
        let mut is_smi = Label::new();
        let mut not_undetectable = Label::new();
        self.basm.jump_if_smi(INTERPRETER_ACCUMULATOR_REGISTER, is_smi.p(), LabelDistance::Near);
        let map_bit_field = INTERPRETER_ACCUMULATOR_REGISTER;
        self.basm.load_map(map_bit_field, INTERPRETER_ACCUMULATOR_REGISTER);
        self.basm.load_word8_field(map_bit_field, map_bit_field, offset_of!(Map, bit_field) as i32);
        self.basm.test_and_branch(
            map_bit_field,
            BitField::<bool, 1, 1, u8>::MASK_BOOL as i32,
            Condition::ZERO_,
            not_undetectable.p(),
            LabelDistance::Near,
        );
        self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
        self.basm.jump(done.p(), LabelDistance::Near);
        self.basm.bind(is_smi.p());
        self.basm.bind(not_undetectable.p());
        self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::FalseValue);
        self.basm.bind(done.p());
    }

    pub unsafe fn visit_test_null(&self) {
        self.select_boolean_constant(
            INTERPRETER_ACCUMULATOR_REGISTER,
            Ptr::to(
                &mut rt::scoped::<function_5<*const __policy_storage, *mut Label, u32>>(rt::function!(
                    move |is_true: Ptr<Label>, distance: LabelDistance| {
                        self.basm.jump_if_root(
                            INTERPRETER_ACCUMULATOR_REGISTER,
                            RootIndex::NullValue,
                            is_true,
                            distance,
                        );
                    }
                ))
                .0,
            ),
        );
    }

    pub unsafe fn visit_test_undefined(&self) {
        self.select_boolean_constant(
            INTERPRETER_ACCUMULATOR_REGISTER,
            Ptr::to(
                &mut rt::scoped::<function_5<*const __policy_storage, *mut Label, u32>>(rt::function!(
                    move |is_true: Ptr<Label>, distance: LabelDistance| {
                        self.basm.jump_if_root(
                            INTERPRETER_ACCUMULATOR_REGISTER,
                            RootIndex::UndefinedValue,
                            is_true,
                            distance,
                        );
                    }
                ))
                .0,
            ),
        );
    }

    pub unsafe fn visit_test_type_of(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let literal_flag = LiteralFlag::from_raw(self.flag8(0) as u8);
        let mut done = Label::new();
        match literal_flag {
            LiteralFlag::Number => {
                let mut is_smi = Label::new();
                let mut is_heap_number = Label::new();
                self.basm.jump_if_smi(INTERPRETER_ACCUMULATOR_REGISTER, is_smi.p(), LabelDistance::Near);
                self.basm.jump_if_object_type_fast(
                    Condition::EQUAL,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    instance_types::HEAP_NUMBER_TYPE,
                    is_heap_number.p(),
                    LabelDistance::Near,
                );
                self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::FalseValue);
                self.basm.jump(done.p(), LabelDistance::Near);
                self.basm.bind(is_smi.p());
                self.basm.bind(is_heap_number.p());
                self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
            }
            LiteralFlag::String => {
                let mut is_smi = Label::new();
                let mut bad_instance_type = Label::new();
                self.basm.jump_if_smi(INTERPRETER_ACCUMULATOR_REGISTER, is_smi.p(), LabelDistance::Near);
                const {
                    assert!(
                        instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE as i32 == instance_types::FIRST_TYPE as i32
                    )
                };
                self.basm.jump_if_object_type(
                    Condition::GREATER_THAN_EQUAL,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    instance_types::FIRST_NONSTRING_TYPE,
                    scratch_scope.acquire_scratch(),
                    bad_instance_type.p(),
                    LabelDistance::Near,
                );
                self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
                self.basm.jump(done.p(), LabelDistance::Near);
                self.basm.bind(is_smi.p());
                self.basm.bind(bad_instance_type.p());
                self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::FalseValue);
            }
            LiteralFlag::Symbol => {
                let mut is_smi = Label::new();
                let mut bad_instance_type = Label::new();
                self.basm.jump_if_smi(INTERPRETER_ACCUMULATOR_REGISTER, is_smi.p(), LabelDistance::Near);
                self.basm.jump_if_object_type_fast(
                    Condition::NOT_EQUAL,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    instance_types::SYMBOL_TYPE,
                    bad_instance_type.p(),
                    LabelDistance::Near,
                );
                self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
                self.basm.jump(done.p(), LabelDistance::Near);
                self.basm.bind(is_smi.p());
                self.basm.bind(bad_instance_type.p());
                self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::FalseValue);
            }
            LiteralFlag::Boolean => {
                let mut is_true = Label::new();
                let mut is_false = Label::new();
                self.basm.jump_if_root(
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::TrueValue,
                    is_true.p(),
                    LabelDistance::Near,
                );
                self.basm.jump_if_root(
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::FalseValue,
                    is_false.p(),
                    LabelDistance::Near,
                );
                self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::FalseValue);
                self.basm.jump(done.p(), LabelDistance::Near);
                self.basm.bind(is_true.p());
                self.basm.bind(is_false.p());
                self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
            }
            LiteralFlag::BigInt => {
                let mut is_smi = Label::new();
                let mut bad_instance_type = Label::new();
                self.basm.jump_if_smi(INTERPRETER_ACCUMULATOR_REGISTER, is_smi.p(), LabelDistance::Near);
                self.basm.jump_if_object_type_fast(
                    Condition::NOT_EQUAL,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    instance_types::BIGINT_TYPE,
                    bad_instance_type.p(),
                    LabelDistance::Near,
                );
                self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
                self.basm.jump(done.p(), LabelDistance::Near);
                self.basm.bind(is_smi.p());
                self.basm.bind(bad_instance_type.p());
                self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::FalseValue);
            }
            LiteralFlag::Undefined => {
                let mut is_smi = Label::new();
                let mut is_null = Label::new();
                let mut not_undetectable = Label::new();
                self.basm.jump_if_smi(INTERPRETER_ACCUMULATOR_REGISTER, is_smi.p(), LabelDistance::Near);
                // null is undetectable, so test it explicitly, and return false.
                self.basm.jump_if_root(
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::NullValue,
                    is_null.p(),
                    LabelDistance::Near,
                );
                // All other undetectable maps are typeof undefined.
                let map_bit_field = INTERPRETER_ACCUMULATOR_REGISTER;
                self.basm.load_map(map_bit_field, INTERPRETER_ACCUMULATOR_REGISTER);
                self.basm.load_word8_field(map_bit_field, map_bit_field, offset_of!(Map, bit_field) as i32);
                self.basm.test_and_branch(
                    map_bit_field,
                    BitField::<bool, 1, 1, u8>::MASK_BOOL as i32,
                    Condition::ZERO_,
                    not_undetectable.p(),
                    LabelDistance::Near,
                );
                self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
                self.basm.jump(done.p(), LabelDistance::Near);
                self.basm.bind(is_smi.p());
                self.basm.bind(is_null.p());
                self.basm.bind(not_undetectable.p());
                self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::FalseValue);
            }
            LiteralFlag::Function => {
                let mut is_smi = Label::new();
                let mut not_callable = Label::new();
                let mut undetectable = Label::new();
                self.basm.jump_if_smi(INTERPRETER_ACCUMULATOR_REGISTER, is_smi.p(), LabelDistance::Near);
                // Check if the map is callable but not undetectable.
                let map_bit_field = INTERPRETER_ACCUMULATOR_REGISTER;
                self.basm.load_map(map_bit_field, INTERPRETER_ACCUMULATOR_REGISTER);
                self.basm.load_word8_field(map_bit_field, map_bit_field, offset_of!(Map, bit_field) as i32);
                self.basm.test_and_branch(
                    map_bit_field,
                    BitField::<bool, 0, 1, u8>::MASK_BOOL as i32,
                    Condition::ZERO_,
                    not_callable.p(),
                    LabelDistance::Near,
                );
                self.basm.test_and_branch(
                    map_bit_field,
                    BitField::<bool, 1, 1, u8>::MASK_BOOL as i32,
                    Condition::NOT_ZERO_,
                    undetectable.p(),
                    LabelDistance::Near,
                );
                self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
                self.basm.jump(done.p(), LabelDistance::Near);
                self.basm.bind(is_smi.p());
                self.basm.bind(not_callable.p());
                self.basm.bind(undetectable.p());
                self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::FalseValue);
            }
            LiteralFlag::Object => {
                let mut is_smi = Label::new();
                let mut is_null = Label::new();
                let mut bad_instance_type = Label::new();
                let mut undetectable_or_callable = Label::new();
                self.basm.jump_if_smi(INTERPRETER_ACCUMULATOR_REGISTER, is_smi.p(), LabelDistance::Near);
                // If the object is null, return true.
                self.basm.jump_if_root(
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::NullValue,
                    is_null.p(),
                    LabelDistance::Near,
                );
                // If the object's instance type isn't within the range, return false.
                const { assert!(instance_types::LAST_JS_RECEIVER_TYPE as i32 == instance_types::LAST_TYPE as i32) };
                let map = scratch_scope.acquire_scratch();
                self.basm.jump_if_object_type(
                    Condition::LESS_THAN,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    instance_types::FIRST_JS_RECEIVER_TYPE,
                    map,
                    bad_instance_type.p(),
                    LabelDistance::Near,
                );
                // If the map is undetectable or callable, return false.
                let map_bit_field = INTERPRETER_ACCUMULATOR_REGISTER;
                self.basm.load_word8_field(map_bit_field, map, offset_of!(Map, bit_field) as i32);
                self.basm.test_and_branch(
                    map_bit_field,
                    BitField::<bool, 1, 1, u8>::MASK_BOOL as i32 | BitField::<bool, 0, 1, u8>::MASK_BOOL as i32,
                    Condition::NOT_ZERO_,
                    undetectable_or_callable.p(),
                    LabelDistance::Near,
                );
                self.basm.bind(is_null.p());
                self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
                self.basm.jump(done.p(), LabelDistance::Near);
                self.basm.bind(is_smi.p());
                self.basm.bind(bad_instance_type.p());
                self.basm.bind(undetectable_or_callable.p());
                self.basm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::FalseValue);
            }
            LiteralFlag::Other => {
                unreachable!();
            }
        }
        self.basm.bind(done.p());
    }

    pub unsafe fn visit_to_name(&self) {
        self.call_builtin_with_arg::<{ builtin::ToName }, _, ArgumentSettingHelper_2<ToNameDescriptor, 0, register_x64::Register>, _, ToNameDescriptor, { NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_to_number(&self) {
        self.call_builtin_with_2_args::<{ builtin::ToNumber_Baseline }, _, _, TypeConversionBaselineDescriptor, 1, _, { TypeConversionBaselineDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.feedback_slot(0));
    }

    pub unsafe fn visit_to_numeric(&self) {
        self.call_builtin_with_2_args::<{ builtin::ToNumeric_Baseline }, _, _, TypeConversionBaselineDescriptor, 1, _, { TypeConversionBaselineDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.feedback_slot(0));
    }

    pub unsafe fn visit_to_object(&self) {
        rt::object!(save_accumulator = SaveAccumulatorScope::construct(self.p(), self.basm.p()));
        self.call_builtin_with_arg::<{ builtin::ToObject }, _, ArgumentSettingHelper_2<ToObjectDescriptor, 0, register_x64::Register>, _, ToObjectDescriptor, { NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER);
        self.store_register(0, INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_to_string(&self) {
        self.call_builtin_with_arg::<{ builtin::ToString }, _, ArgumentSettingHelper_2<ToStringDescriptor, 0, register_x64::Register>, _, ToStringDescriptor, { NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_to_boolean(&self) {
        self.call_builtin_with_arg::<{ builtin::ToBoolean }, _, ArgumentSettingHelper_2<ToBooleanDescriptor, 0, register_x64::Register>, _, ToBooleanDescriptor, { ToBooleanDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_create_regexp_literal(&self) {
        self.call_builtin_with_4_args::<{ builtin::CreateRegExpLiteral }, _, _, _, _, CreateRegExpLiteralDescriptor, _, _, _, _, _, { NO_CONTEXT }>(/* feedback vector */ self.feedback_vector(), /* slot */ self.feedback_slot_as_tagged(1), /* pattern */ self.constant::<HeapObject>(0), self.flag16_as_smi(2)); // flags
    }

    pub unsafe fn visit_create_array_literal(&self) {
        let flags = self.flag8(2);
        let flags_raw = BitField::<i32, 0, 5, u8>::decode(flags as u8);
        if (flags & BitField::<bool, 5, 1, u8>::MASK_BOOL as u32) != 0 {
            self.call_builtin_with_4_args::<{ builtin::CreateShallowArrayLiteral }, _, _, _, _, CreateShallowArrayLiteralDescriptor, _, _, _, _, _, { NO_CONTEXT }>(/* feedback vector */ self.feedback_vector(), /* slot */ self.feedback_slot_as_tagged(1), /* constant elements */ self.constant::<HeapObject>(0), Smi::from_int(flags_raw)); // flags
        } else {
            self.call_builtin_with_4_args::<{ builtin::CreateArrayFromSlowBoilerplate }, _, _, _, _, CreateArrayFromSlowBoilerplateDescriptor, _, _, _, _, _, { CreateArrayFromSlowBoilerplateDescriptor::NO_CONTEXT }>(/* feedback vector */ self.feedback_vector(), /* slot */ self.feedback_slot_as_tagged(1), /* constant elements */ self.constant::<HeapObject>(0), Smi::from_int(flags_raw)); // flags
        }
    }

    pub unsafe fn visit_create_array_from_iterable(&self) {
        self.call_builtin_with_arg::<{ builtin::IterableToListWithSymbolLookup }, _, ArgumentSettingHelper_2<IterableToListWithSymbolLookupDescriptor, 0, register_x64::Register>, _, IterableToListWithSymbolLookupDescriptor, { IterableToListWithSymbolLookupDescriptor::NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER); // iterable
    }

    pub unsafe fn visit_create_empty_array_literal(&self) {
        self.call_builtin_with_2_args::<{ builtin::CreateEmptyArrayLiteral }, _, _, CreateEmptyArrayLiteralDescriptor, _, _, { NO_CONTEXT }>(self.feedback_vector(), self.feedback_slot_as_tagged(0));
    }

    pub unsafe fn visit_create_object_literal(&self) {
        let flags = self.flag8(2);
        let flags_raw = BitField::<i32, 0, 5, u8>::decode(flags as u8);
        if (flags & BitField::<bool, 5, 1, u8>::MASK_BOOL as u32) != 0 {
            self.call_builtin_with_4_args::<{ builtin::CreateShallowObjectLiteral }, _, _, _, _, CreateShallowObjectLiteralDescriptor, _, _, _, _, _, { NO_CONTEXT }>(/* feedback vector */ self.feedback_vector(), /* slot */ self.feedback_slot_as_tagged(1), /* boilerplate */ self.constant::<ObjectBoilerplateDescription>(0), Smi::from_int(flags_raw)); // flags
        } else {
            self.call_builtin_with_4_args::<{ builtin::CreateObjectFromSlowBoilerplate }, _, _, _, _, CreateObjectFromSlowBoilerplateDescriptor, _, _, _, _, _, { CreateObjectFromSlowBoilerplateDescriptor::NO_CONTEXT }>(/* feedback vector */ self.feedback_vector(), /* slot */ self.feedback_slot_as_tagged(1), /* boilerplate */ self.constant::<ObjectBoilerplateDescription>(0), Smi::from_int(flags_raw)); // flags
        }
    }

    pub unsafe fn visit_create_empty_object_literal(&self) {
        self.call_builtin::<{ builtin::CreateEmptyLiteralObject }, CreateEmptyLiteralObjectDescriptor, { NO_CONTEXT }>(
        );
    }

    pub unsafe fn visit_clone_object(&self) {
        let flags = self.flag8(1);
        let raw_flags = BitField::<i32, 0, 5, u8>::decode(flags as u8);
        self.call_builtin_with_3_args::<{ builtin::CloneObjectICBaseline }, _, _, _, CloneObjectBaselineDescriptor, 2, (), { CloneObjectBaselineDescriptor::NO_CONTEXT }>(/* source */ self.register_operand(0), /* flags */ Smi::from_int(raw_flags), self.feedback_slot_as_tagged(2)); // slot
    }

    pub unsafe fn visit_get_template_object(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        self.call_builtin_with_4_args::<{ builtin::GetTemplateObject }, _, _, _, _, GetTemplateObjectDescriptor, _, _, _, _, _, { NO_CONTEXT }>(/* shared function info */ self.shared_function_info, /* description */ self.constant::<HeapObject>(0), /* slot */ self.feedback_slot(1), self.feedback_vector()); // feedback_vector
    }

    pub unsafe fn visit_create_closure(&self) {
        let feedback_cell = StaticCallInterfaceDescriptor::<FastNewClosureBaselineDescriptor>::get_register_parameter(
            FastNewClosureBaselineDescriptorParameterIndices::FeedbackCell as i32,
        );
        self.load_closure_feedback_array(feedback_cell);
        self.basm.load_fixed_array_element(feedback_cell, feedback_cell, self.feedback_slot(1) as i32);
        let flags = self.flag8(2);
        if BitField::<bool, 0, 1, u8>::decode::<{ BitField::<bool, 0, 1, u8>::MASK_BOOL }>(flags as u8) {
            self.call_builtin_with_2_args::<{ builtin::FastNewClosureBaseline }, _, _, FastNewClosureBaselineDescriptor, _, _, { FastNewClosureBaselineDescriptor::NO_CONTEXT }>(self.constant::<SharedFunctionInfo>(0), feedback_cell);
        } else {
            self.call_runtime_3(FunctionId::NewClosure, self.constant::<SharedFunctionInfo>(0), feedback_cell);
        }
    }

    pub unsafe fn visit_create_block_context(&self) {
        self.call_runtime::<_, PushHelper<Handle_2<ScopeInfo>>>(
            FunctionId::PushBlockContext,
            self.constant::<ScopeInfo>(0),
        );
    }

    pub unsafe fn visit_create_catch_context(&self) {
        self.call_runtime_3(
            FunctionId::PushCatchContext,
            /* exception */ self.register_operand(0),
            self.constant::<ScopeInfo>(1),
        );
    }

    pub unsafe fn visit_create_function_context(&self) {
        let info = self.constant::<ScopeInfo>(0);
        let slot_count = self.uint(1);
        rt::dcheck!(slot_count as i128 <= ConstructorBuiltins::maximum_function_context_slots() as i128);
        // DCHECK_EQ(info->scope_type(), ScopeType::FUNCTION_SCOPE);
        self.call_builtin_with_2_args::<{ builtin::FastNewFunctionContextFunction }, _, _, FastNewFunctionContextFunctionDescriptor, _, _, { NO_CONTEXT }>(info, slot_count);
    }

    pub unsafe fn visit_create_function_context_with_cells(&self) {
        let info = self.constant::<ScopeInfo>(0);
        let slot_count = self.uint(1);
        rt::dcheck!(slot_count as i128 <= ConstructorBuiltins::maximum_function_context_slots() as i128);
        // DCHECK_EQ(info->scope_type(), ScopeType::FUNCTION_SCOPE);
        self.call_builtin_with_2_args::<{ builtin::FastNewFunctionContextFunctionWithCells }, _, _, FastNewFunctionContextFunctionWithCellsDescriptor, _, _, { NO_CONTEXT }>(info, slot_count);
    }

    pub unsafe fn visit_create_eval_context(&self) {
        let info = self.constant::<ScopeInfo>(0);
        let slot_count = self.uint(1);
        if slot_count < ConstructorBuiltins::maximum_function_context_slots() as u32 {
            // DCHECK_EQ(info->scope_type(), ScopeType::EVAL_SCOPE);
            self.call_builtin_with_2_args::<{ builtin::FastNewFunctionContextEval }, _, _, FastNewFunctionContextEvalDescriptor, _, _, { NO_CONTEXT }>(info, slot_count);
        } else {
            self.call_runtime::<_, PushHelper<Handle_2<ScopeInfo>>>(
                FunctionId::NewFunctionContext,
                self.constant::<ScopeInfo>(0),
            );
        }
    }

    pub unsafe fn visit_create_with_context(&self) {
        self.call_runtime_3(
            FunctionId::PushWithContext,
            /* object */ self.register_operand(0),
            self.constant::<ScopeInfo>(1),
        );
    }

    pub unsafe fn visit_create_mapped_arguments(&self) {
        if self.shared_function_info.has_duplicate_parameters() {
            self.call_runtime::<_, PushHelper<Operand>>(FunctionId::NewSloppyArguments, self.basm.function_operand());
        } else {
            self.call_builtin_with_arg::<{ builtin::FastNewSloppyArguments }, _, ArgumentSettingHelper_2<FastNewSloppyArgumentsDescriptor, 0, Operand>, _, FastNewSloppyArgumentsDescriptor, { NO_CONTEXT }>(self.basm.function_operand());
        }
    }

    pub unsafe fn visit_create_unmapped_arguments(&self) {
        self.call_builtin_with_arg::<{ builtin::FastNewStrictArguments }, _, ArgumentSettingHelper_2<FastNewStrictArgumentsDescriptor, 0, Operand>, _, FastNewStrictArgumentsDescriptor, { NO_CONTEXT }>(self.basm.function_operand());
    }

    pub unsafe fn visit_create_rest_parameter(&self) {
        self.call_builtin_with_arg::<{ builtin::FastNewRestArguments }, _, ArgumentSettingHelper_2<FastNewRestArgumentsDescriptor, 0, Operand>, _, FastNewRestArgumentsDescriptor, { NO_CONTEXT }>(self.basm.function_operand());
    }

    pub unsafe fn visit_jump_loop(&self) {
        let mut osr_armed = Label::new();
        let mut osr_not_armed = Label::new();
        let loop_depth = self.iterator().get_immediate_operand(1);
        let feedback_vector: register_x64::Register;
        let osr_state: register_x64::Register;
        {
            rt::object!(temps = ScratchRegisterScope::construct(self.basm.p()));
            feedback_vector = temps.acquire_scratch();
            osr_state = temps.acquire_scratch();
            self.load_feedback_vector(feedback_vector);
            self.basm.load_word8_field(osr_state, feedback_vector, offset_of!(FeedbackVector, osr_state) as i32);
            self.basm.jump_if_byte(
                Condition::UNSIGNED_GREATER_THAN,
                osr_state,
                loop_depth,
                osr_armed.p(),
                LabelDistance::Near,
            );
        }
        self.basm.bind(osr_not_armed.p());
        let label = self.labels.offset(self.iterator().get_jump_target_offset() as isize);
        let mut weight = self
            .iterator()
            .get_relative_jump_target_offset()
            .wrapping_sub(self.iterator().current_bytecode_size_without_prefix());
        // We can pass in the same label twice since it's a back edge and thus already
        // bound.
        rt::dcheck!(label.is_bound());
        self.update_interrupt_budget_and_jump_to_label(
            weight,
            label,
            label,
            BaselineCompilerStackCheckBehavior::EnableStackCheck,
        );
        self.basm.bind(osr_armed.p());
        let maybe_target_code = OnStackReplacementDescriptor::maybe_target_code_register();
        let mut osr = Label::new();
        {
            rt::object!(temps = ScratchRegisterScope::construct(self.basm.p()));
            let scratch0 = temps.acquire_scratch();
            let scratch1 = temps.acquire_scratch();
            // DCHECK_EQ(scratch0, feedback_vector);
            // DCHECK_EQ(scratch1, osr_state);
            rt::dcheck!(!are_aliased(maybe_target_code, scratch0, scratch1));
            self.basm.try_load_optimized_osr_code(
                maybe_target_code,
                scratch0,
                self.iterator().get_slot_operand(2),
                osr.p(),
                LabelDistance::Near,
            );
            self.basm.decode_field(scratch1);
            self.basm.jump_if_byte(
                Condition::UNSIGNED_LESS_THAN_EQUAL,
                scratch1,
                loop_depth,
                osr_not_armed.p(),
                LabelDistance::Near,
            );
        }
        self.basm.bind(osr.p());
        let mut do_osr = Label::new();
        weight = clamp_mul(self.bytecode.length(), V8_FLAGS.osr_to_tierup.value()).to_value();
        self.basm.push::<_, PushHelper<register_x64::Register>>(maybe_target_code);
        self.update_interrupt_budget_and_jump_to_label(
            weight.wrapping_neg(),
            Ptr::null(),
            do_osr.p(),
            BaselineCompilerStackCheckBehavior::DisableStackCheck,
        );
        self.basm.bind(do_osr.p());
        let expected_param_count = OnStackReplacementDescriptor::expected_parameter_count_register();
        self.basm.move_smi(expected_param_count, Smi::from_int(self.bytecode.parameter_count() as i32));
        self.basm.pop(maybe_target_code);
        self.call_builtin_with_2_args::<{ builtin::BaselineOnStackReplacement }, _, _, OnStackReplacementDescriptor, 1, _, { NO_CONTEXT }>(maybe_target_code, expected_param_count);
        self.basm.add_to_interrupt_budget_and_jump_if_not_exceeded(weight, Ptr::null());
        self.basm.jump(osr_not_armed.p(), LabelDistance::Near);
    }

    pub unsafe fn visit_jump(&self) { self.basm.jump(self.build_forward_jump_label(), LabelDistance::Far); }

    pub unsafe fn visit_jump_constant(&self) { self.visit_jump(); }

    pub unsafe fn visit_jump_if_null_constant(&self) { self.visit_jump_if_null(); }

    pub unsafe fn visit_jump_if_not_null_constant(&self) { self.visit_jump_if_not_null(); }

    pub unsafe fn visit_jump_if_undefined_constant(&self) { self.visit_jump_if_undefined(); }

    pub unsafe fn visit_jump_if_not_undefined_constant(&self) { self.visit_jump_if_not_undefined(); }

    pub unsafe fn visit_jump_if_undefined_or_null_constant(&self) { self.visit_jump_if_undefined_or_null(); }

    pub unsafe fn visit_jump_if_true_constant(&self) { self.visit_jump_if_true(); }

    pub unsafe fn visit_jump_if_false_constant(&self) { self.visit_jump_if_false(); }

    pub unsafe fn visit_jump_if_js_receiver_constant(&self) { self.visit_jump_if_js_receiver(); }

    pub unsafe fn visit_jump_if_for_in_done_constant(&self) { self.visit_jump_if_for_in_done(); }

    pub unsafe fn visit_jump_if_to_boolean_true_constant(&self) { self.visit_jump_if_to_boolean_true(); }

    pub unsafe fn visit_jump_if_to_boolean_false_constant(&self) { self.visit_jump_if_to_boolean_false(); }

    pub unsafe fn visit_jump_if_to_boolean_true(&self) {
        let mut dont_jump = Label::new();
        self.jump_if_to_boolean(false, dont_jump.p(), LabelDistance::Near);
        self.basm.jump(self.build_forward_jump_label(), LabelDistance::Far);
        self.basm.bind(dont_jump.p());
    }

    pub unsafe fn visit_jump_if_to_boolean_false(&self) {
        let mut dont_jump = Label::new();
        self.jump_if_to_boolean(true, dont_jump.p(), LabelDistance::Near);
        self.basm.jump(self.build_forward_jump_label(), LabelDistance::Far);
        self.basm.bind(dont_jump.p());
    }

    pub unsafe fn visit_jump_if_true(&self) { self.jump_if_root(RootIndex::TrueValue); }

    pub unsafe fn visit_jump_if_false(&self) { self.jump_if_root(RootIndex::FalseValue); }

    pub unsafe fn visit_jump_if_null(&self) { self.jump_if_root(RootIndex::NullValue); }

    pub unsafe fn visit_jump_if_not_null(&self) { self.jump_if_not_root(RootIndex::NullValue); }

    pub unsafe fn visit_jump_if_undefined(&self) { self.jump_if_root(RootIndex::UndefinedValue); }

    pub unsafe fn visit_jump_if_not_undefined(&self) { self.jump_if_not_root(RootIndex::UndefinedValue); }

    pub unsafe fn visit_jump_if_undefined_or_null(&self) {
        let mut do_jump = Label::new();
        let mut dont_jump = Label::new();
        self.basm.jump_if_root(
            INTERPRETER_ACCUMULATOR_REGISTER,
            RootIndex::UndefinedValue,
            do_jump.p(),
            LabelDistance::Far,
        );
        self.basm.jump_if_not_root(
            INTERPRETER_ACCUMULATOR_REGISTER,
            RootIndex::NullValue,
            dont_jump.p(),
            LabelDistance::Near,
        );
        self.basm.bind(do_jump.p());
        self.basm.jump(self.build_forward_jump_label(), LabelDistance::Far);
        self.basm.bind(dont_jump.p());
    }

    pub unsafe fn visit_jump_if_js_receiver(&self) {
        let mut is_smi = Label::new();
        let mut dont_jump = Label::new();
        self.basm.jump_if_smi(INTERPRETER_ACCUMULATOR_REGISTER, is_smi.p(), LabelDistance::Near);
        self.basm.jump_if_js_any_is_primitive(INTERPRETER_ACCUMULATOR_REGISTER, dont_jump.p(), LabelDistance::Near);
        self.basm.jump(self.build_forward_jump_label(), LabelDistance::Far);
        self.basm.bind(is_smi.p());
        self.basm.bind(dont_jump.p());
    }

    pub unsafe fn visit_jump_if_for_in_done(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let index = scratch_scope.acquire_scratch();
        self.load_register(index, 1);
        self.basm.jump_if_tagged_operand(
            Condition::EQUAL,
            index,
            BaselineAssembler::register_frame_operand(self.register_operand(2)),
            self.build_forward_jump_label(),
            LabelDistance::Far,
        );
    }

    pub unsafe fn visit_switch_on_smi_no_feedback(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let offsets = self.iterator().get_jump_table_target_offsets();
        if offsets.size() == 0 {
            return;
        }
        let case_value_base = (*Ptr::to(&mut offsets.begin())).deref().case_value;
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[Ptr<Label>; 0]>, Ptr<Label>>,
            labels = make_unique_with_n::<Ptr<Label>>(offsets.size() as usize)
        );
        let begin = offsets.begin();
        let end = offsets.end();
        while begin.ne(end.p()) {
            let offset = begin.deref();
            *labels.index(offset.case_value.wrapping_sub(case_value_base) as usize).m() =
                self.ensure_label(offset.target_offset, StrongAlias::new(false));
            begin.inc();
        }
        let case_value = scratch_scope.acquire_scratch();
        self.basm.smi_untag(case_value, INTERPRETER_ACCUMULATOR_REGISTER);
        self.basm.switch(case_value, case_value_base, labels.get(), offsets.size());
    }

    pub unsafe fn visit_for_in_enumerate(&self) {
        self.call_builtin_with_arg::<{ builtin::ForInEnumerate }, _, ArgumentSettingHelper_2<ForInEnumerateDescriptor, 0, Register>, _, ForInEnumerateDescriptor, { ForInEnumerateDescriptor::NO_CONTEXT }>(self.register_operand(0));
    }

    pub unsafe fn visit_for_in_prepare(&self) {
        self.store_register(0, INTERPRETER_ACCUMULATOR_REGISTER);
        self.call_builtin_with_3_args::<{ builtin::ForInPrepare }, _, _, _, ForInPrepareDescriptor, 0, (), { NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, self.feedback_slot_as_tagged(1), self.feedback_vector());
        let first = self.iterator().get_register_operand(0);
        let second = Register::new(first.index().wrapping_add(1));
        let third = Register::new(first.index().wrapping_add(2));
        self.basm.store_register(second, RETURN_REGISTER0);
        self.basm.store_register(third, RETURN_REGISTER1);
    }

    pub unsafe fn visit_for_in_next(&self) {
        let pair { first: cache_type, second: cache_array } = self.iterator().get_register_pair_operand(2);
        self.call_builtin_with_6_args::<{ builtin::ForInNext }, _, _, _, _, _, _, ForInNextDescriptor, _, _, _, _, _, { NO_CONTEXT }>(/* vector slot */ self.feedback_slot(3), /* object */ self.register_operand(0), /* cache array */ cache_array, /* cache type */ cache_type, /* index */ self.register_operand(1), self.feedback_vector()); // feedback vector
    }

    pub unsafe fn visit_for_in_step(&self) {
        self.basm.increment_smi(BaselineAssembler::register_frame_operand(self.register_operand(0)));
    }

    pub unsafe fn visit_set_pending_message(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let pending_message = scratch_scope.acquire_scratch();
        self.basm.move_external_reference(
            pending_message,
            ExternalReference::address_of_pending_message_local_isolate(self.local_isolate),
        );
        let tmp = scratch_scope.acquire_scratch();
        self.basm.move__2(tmp, INTERPRETER_ACCUMULATOR_REGISTER);
        self.basm.move_operand(INTERPRETER_ACCUMULATOR_REGISTER, {
            rt::local!(v = Operand::construct(pending_message, 0));
            *v
        });
        self.basm.move_operand_operand(
            {
                rt::local!(v = Operand::construct(pending_message, 0));
                *v
            },
            tmp,
        );
    }

    pub unsafe fn visit_throw(&self) {
        self.call_runtime::<_, PushHelper<register_x64::Register>>(FunctionId::Throw, INTERPRETER_ACCUMULATOR_REGISTER);
        self.basm.trap();
    }

    pub unsafe fn visit_re_throw(&self) {
        self.call_runtime::<_, PushHelper<register_x64::Register>>(
            FunctionId::ReThrow,
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
        self.basm.trap();
    }

    pub unsafe fn visit_return(&self) {
        let profiling_weight =
            self.iterator().current_offset().wrapping_add(self.iterator().current_bytecode_size_without_prefix());
        let parameter_count = self.bytecode.parameter_count() as i32;
        self.tail_call_builtin(parameter_count, profiling_weight.wrapping_neg());
    }

    pub unsafe fn visit_throw_reference_error_if_tdz_hole(&self) {
        let mut done = Label::new();
        self.basm.jump_if_not_root(
            INTERPRETER_ACCUMULATOR_REGISTER,
            RootIndex::TdzHoleValue,
            done.p(),
            LabelDistance::Far,
        );
        self.call_runtime::<_, PushHelper<Handle_2<Name>>>(
            FunctionId::ThrowAccessedUninitializedVariable,
            self.constant::<Name>(0),
        );
        // Unreachable.
        self.basm.trap();
        self.basm.bind(done.p());
    }

    pub unsafe fn visit_throw_super_not_called_if_tdz_hole(&self) {
        let mut done = Label::new();
        self.basm.jump_if_not_root(
            INTERPRETER_ACCUMULATOR_REGISTER,
            RootIndex::TdzHoleValue,
            done.p(),
            LabelDistance::Far,
        );
        self.call_runtime_2(FunctionId::ThrowSuperNotCalled);
        // Unreachable.
        self.basm.trap();
        self.basm.bind(done.p());
    }

    pub unsafe fn visit_throw_super_already_called_if_not_tdz_hole(&self) {
        let mut done = Label::new();
        self.basm.jump_if_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TdzHoleValue, done.p(), LabelDistance::Far);
        self.call_runtime_2(FunctionId::ThrowSuperAlreadyCalledError);
        // Unreachable.
        self.basm.trap();
        self.basm.bind(done.p());
    }

    pub unsafe fn visit_throw_if_not_super_constructor(&self) {
        let mut done = Label::new();
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let reg = scratch_scope.acquire_scratch();
        self.load_register(reg, 0);
        let map_bit_field = scratch_scope.acquire_scratch();
        self.basm.load_map(map_bit_field, reg);
        self.basm.load_word8_field(map_bit_field, map_bit_field, offset_of!(Map, bit_field) as i32);
        self.basm.test_and_branch(
            map_bit_field,
            BitField::<bool, 5, 1, u8>::MASK_BOOL as i32,
            Condition::NOT_ZERO_,
            done.p(),
            LabelDistance::Near,
        );
        self.call_runtime_3(FunctionId::ThrowNotSuperConstructor, reg, self.basm.function_operand());
        self.basm.bind(done.p());
    }

    pub unsafe fn visit_switch_on_generator_state(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let mut fallthrough = Label::new();
        let generator_object = scratch_scope.acquire_scratch();
        self.load_register(generator_object, 0);
        self.basm.jump_if_root(generator_object, RootIndex::UndefinedValue, fallthrough.p(), LabelDistance::Far);
        let continuation = scratch_scope.acquire_scratch();
        self.basm.load_tagged_signed_field_and_untag(
            continuation,
            generator_object,
            offset_of!(JSGeneratorObject, continuation) as i32,
        );
        self.basm.store_tagged_signed_field(
            generator_object,
            offset_of!(JSGeneratorObject, continuation) as i32,
            Smi::from_int(JSGeneratorObject::GENERATOR_EXECUTING),
        );
        let context = scratch_scope.acquire_scratch();
        self.basm.load_tagged_field(context, generator_object, offset_of!(JSGeneratorObject, context) as i32);
        self.basm.store_context(context);
        let offsets = self.iterator().get_jump_table_target_offsets();
        if 0 < offsets.size() {
            rt::dcheck!(0 == (*Ptr::to(&mut offsets.begin())).deref().case_value);
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[Ptr<Label>; 0]>, Ptr<Label>>,
                labels = make_unique_with_n::<Ptr<Label>>(offsets.size() as usize)
            );
            let begin = offsets.begin();
            let end = offsets.end();
            while begin.ne(end.p()) {
                let offset = begin.deref();
                *labels.index(offset.case_value as usize).m() =
                    self.ensure_label(offset.target_offset, StrongAlias::new(false));
                begin.inc();
            }
            self.basm.switch(continuation, 0, labels.get(), offsets.size());
            // We should never fall through this switch.
            // TODO(v8:11429,leszeks): Maybe remove the fallthrough check in the Switch?
            self.basm.trap();
        }
        self.basm.bind(fallthrough.p());
    }

    pub unsafe fn visit_suspend_generator(&self) {
        rt::dcheck!(self.iterator().get_register_operand(1).eq(Register::new(0)));
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let generator_object = scratch_scope.acquire_scratch();
        self.load_register(generator_object, 0);
        {
            rt::object!(accumulator_scope = SaveAccumulatorScope::construct(self.p(), self.basm.p()));
            let bytecode_offset = BytecodeArray::HEADER_SIZE.wrapping_add(self.iterator().current_offset());
            self.call_builtin_with_4_args::<{ builtin::SuspendGeneratorBaseline }, _, _, _, _, SuspendGeneratorBaselineDescriptor, 1, 2, 3, (), (), { SuspendGeneratorBaselineDescriptor::NO_CONTEXT }>(generator_object, /* suspend_id */ self.uint(3) as i32, bytecode_offset, self.register_count(2) as i32); // register_count
        }
        let parameter_count = self.bytecode.parameter_count() as i32;
        self.tail_call_builtin(parameter_count, 0);
    }

    pub unsafe fn visit_resume_generator(&self) {
        rt::dcheck!(self.iterator().get_register_operand(1).eq(Register::new(0)));
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let generator_object = scratch_scope.acquire_scratch();
        self.load_register(generator_object, 0);
        self.call_builtin_with_2_args::<{ builtin::ResumeGeneratorBaseline }, _, _, ResumeGeneratorBaselineDescriptor, 1, _, { ResumeGeneratorBaselineDescriptor::NO_CONTEXT }>(generator_object, self.register_count(2) as i32); // register_count
    }

    pub unsafe fn visit_for_of_next(&self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.basm.p()));
        let object = scratch_scope.acquire_scratch();
        let next = scratch_scope.acquire_scratch();
        self.basm.load_register(object, self.register_operand(0));
        self.basm.load_register(next, self.register_operand(1));
        self.call_builtin_with_3_args::<{ builtin::ForOfNextBaseline }, _, _, _, ForOfNextBaselineDescriptor, 2, (), { NO_CONTEXT }>(/* object */ object, /* next */ next, self.feedback_slot_as_smi(2)); // call_slot
    }

    pub unsafe fn visit_get_iterator(&self) {
        self.call_builtin_with_3_args::<{ builtin::GetIteratorBaseline }, _, _, _, GetIteratorBaselineDescriptor, 0, (), { GetIteratorBaselineDescriptor::NO_CONTEXT }>(/* receiver */ self.register_operand(0), /* load_slot */ self.feedback_slot_as_tagged(1), self.feedback_slot_as_tagged(2)); // call_slot
    }

    pub unsafe fn visit_array_destructure(&self) {
        let first_reg = self.register_operand(0);
        let count = self.register_count(1);
        let first_reg_addr = StaticCallInterfaceDescriptor::<ArrayDestructureDescriptor>::get_register_parameter(2);
        self.basm.register_frame_address(first_reg, first_reg_addr);
        self.call_builtin_with_3_args::<{ builtin::ArrayDestructure }, _, _, _, ArrayDestructureDescriptor, 2, (), { NO_CONTEXT }>(INTERPRETER_ACCUMULATOR_REGISTER, count as i32, first_reg_addr);
    }

    pub unsafe fn visit_debugger(&self) { self.call_runtime_2(FunctionId::HandleDebuggerStatement); }

    pub unsafe fn visit_inc_block_counter(&self) {
        rt::object!(accumulator_scope = SaveAccumulatorScope::construct(self.p(), self.basm.p()));
        self.call_builtin_with_2_args::<{ builtin::IncBlockCounter }, _, _, IncBlockCounterDescriptor, _, _, { NO_CONTEXT }>(self.basm.function_operand(), self.coverage_slot_as_smi(0)); // coverage array slot
    }

    pub unsafe fn visit_abort(&self) {
        self.call_runtime::<_, PushHelper<TaggedSmi>>(FunctionId::Abort, self.abort_reason_as_smi(0));
        self.basm.trap();
    }

    pub unsafe fn visit_wide(&self) {
        // Consumed by the BytecodeArrayIterator.
        unreachable!()
    }

    pub unsafe fn visit_extra_wide(&self) {
        // Consumed by the BytecodeArrayIterator.
        unreachable!()
    }

    pub unsafe fn visit_illegal(&self) {
        // Not emitted in valid bytecode.
        unreachable!()
    }

    pub unsafe fn visit_debug_break0(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break1(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break2(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break3(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break4(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break5(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break6(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break_extra_wide(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break_wide(&self) { rt::fatal!(v8_fatal, c"unreachable code") }
}

impl SaveAccumulatorScope {
    pub unsafe fn construct(&self, compiler: Ptr<BaselineCompiler>, assembler: Ptr<BaselineAssembler>) {
        self.m().assembler = assembler;
        self.assembler.push::<_, PushHelper<register_x64::Register>>(INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn destroy(&self) { self.assembler.pop(INTERPRETER_ACCUMULATOR_REGISTER); }
}
