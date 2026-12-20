// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/baseline-compiler.cc, src/baseline/baseline-compiler.h

use crate::instance_types;
use crate::experimental::redline::fast::scope::Call;
use crate::include::v8_internal::KB;
use crate::lib::bit::bit_ceil;
use crate::lib::functional::{Construct_4, __policy_func_140, function_87};
use crate::lib::memory::{UniquePtrAssemblerBuffer, UniquePtrLabelPtrArray, make_unique_with_n};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::utility::pair;
use crate::lib::variant::variant_2;
use crate::lib::vector::VectorWasmType;
use crate::opaque::{CodeObjectRequiredTag, MarkAsIndirectJumpTargetTag};
use crate::src::base::bit_field::{
    BitFieldBool0U8, BitFieldBool1U8, BitFieldBool5U8, BitFieldI32_0_5, BitFieldLanguageMode0U8,
};
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::numerics::checked_math::{CheckedNumeric, mul};
use crate::src::base::numerics::clamped_math::clamp_mul;
use crate::src::base::numerics::safe_conversions_impl::IntegerRepresentation;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vlq::vlq_encode_unsigned_u8;
use crate::src::baseline::baseline_assembler::{BaselineAssembler, CompressionMode, Move};
use crate::src::baseline::x64::baseline_assembler_x64::{
    Push, PushHelper, PushHelperRegisterList, PushReverse, PushSingle, ScratchRegisterScope,
};
use crate::src::baseline::x64::baseline_compiler_x64::FALLBACK_BUILTIN_CALL_JUMP_MODE_FOR_BASELINE;
use crate::src::builtins::builtins_constructor::ConstructorBuiltins;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, BuiltinCallJumpMode, new_assembler_buffer};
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
    OnStackReplacementDescriptor, Registers, ResumeGeneratorBaselineDescriptor, STACK_ARGUMENT_ORDER,
    StackArgumentOrder, StaticCallInterfaceDescriptor, StoreBaselineDescriptor, StoreGlobalBaselineDescriptor,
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
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{
    AddStringConstantAndInternalizeVariant, AllocationType, BinaryOperationFeedback, BinaryOperationFeedbackType,
    BinaryOperationFeedbackTypeIndex, CompareOperationFeedback, CompareOperationFeedbackType,
    CompareOperationFeedbackTypeIndex, EMBEDDED_FEEDBACK_OPERAND_INDEX, LanguageMode,
    UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX, js_parameter_count,
};
use crate::src::common::operation::Operation;
use crate::src::copies::base::macros::round_up_x_i32;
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
use crate::src::handles::handles::{DirectHandle, Handle, HandleInterpreterData};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::CodeBuilder;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::interpreter::bytecode_array_iterator::{
    BytecodeArrayIterator, JumpTableTargetOffsets, JumpTableTargetOffsetsIterator,
};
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
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBaseTrustedByteArray, TrustedByteArray};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_generator::{JSGeneratorObject, ResumeMode};
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::{InterpreterData, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedSmi, TaggedTaggedIndex};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::check::sbxcheck_eq;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::memcopy::mem_copy;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOffsetTableBuilder {
    pub previous_pc: usize,
    pub bytes: VectorWasmType,
}

impl BytecodeOffsetTableBuilder {
    #[inline]
    pub unsafe fn new() -> Self { Self { previous_pc: 0, bytes: VectorWasmType::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorWasmType::destroy(&raw mut (*this).bytes); }

    #[inline]
    pub unsafe fn add_position(this: *mut Self, pc_offset: usize) {
        let pc_diff = pc_offset.wrapping_sub((*this).previous_pc);
        vlq_encode_unsigned_u8(&raw mut (*this).bytes, pc_diff as u32);
        (*this).previous_pc = pc_offset;
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, size: usize) { VectorWasmType::reserve_3(&raw mut (*this).bytes, size); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler {
    pub local_isolate: *mut LocalIsolate,
    pub stats: *mut RuntimeCallStats,
    pub shared_function_info: Handle<SharedFunctionInfo>,
    pub interpreter_data: Handle<HeapObject>,
    pub bytecode: Handle<BytecodeArray>,
    pub zone: Zone,
    pub masm: MacroAssembler,
    pub basm: BaselineAssembler,
    pub iterator: BytecodeArrayIterator,
    pub bytecode_offset_table_builder: BytecodeOffsetTableBuilder,
    pub allow_sparkplug_plus: bool,
    pub labels: *mut Label,
    pub label_tags: BitVector,
}

impl BaselineCompiler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeOffsetTableBuilder::destroy(&raw mut (*this).bytecode_offset_table_builder);
        BytecodeArrayIterator::destroy(&raw mut (*this).iterator);
        MacroAssembler::destroy(&raw mut (*this).masm);
        Zone::destroy(&raw mut (*this).zone);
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
    pub unsafe fn iterator(this: *mut Self) -> *const BytecodeArrayIterator { &raw const (*this).iterator }

    #[inline]
    pub unsafe fn ensure_label(
        this: *mut Self,
        offset: i32,
        mark: StrongAlias<MarkAsIndirectJumpTargetTag, bool>,
    ) -> *mut Label {
        let label = (*this).labels.offset(offset as isize);
        if !BitVector::contains(&raw const (*this).label_tags, offset.wrapping_mul(2)) {
            BitVector::add(&raw mut (*this).label_tags, offset.wrapping_mul(2));
            rt::new_at(label, Label::new());
        }
        if *StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::to_bool(&raw const mark) {
            Self::mark_indirect_jump_target(this, offset);
        }
        label
    }

    #[inline]
    pub unsafe fn is_jump_target(this: *const Self, offset: i32) -> bool {
        BitVector::contains(&raw const (*this).label_tags, offset.wrapping_mul(2))
    }

    #[inline]
    pub unsafe fn is_indirect_jump_target(this: *const Self, offset: i32) -> bool {
        BitVector::contains(&raw const (*this).label_tags, offset.wrapping_mul(2).wrapping_add(1))
    }

    #[inline]
    pub unsafe fn mark_indirect_jump_target(this: *mut Self, offset: i32) {
        BitVector::add(&raw mut (*this).label_tags, offset.wrapping_mul(2).wrapping_add(1));
    }
}

impl rt::Destroy for BaselineCompiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BaselineCompiler) { BaselineCompiler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveAccumulatorScope {
    pub assembler: *mut BaselineAssembler,
}

impl rt::Destroy for SaveAccumulatorScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveAccumulatorScope) { SaveAccumulatorScope::destroy(this) }
}

impl BytecodeOffsetTableBuilder {
    pub unsafe fn to_bytecode_offset_table(this: *mut Self, isolate: *mut LocalIsolate) -> Handle<TrustedByteArray> {
        if VectorWasmType::empty(&raw const (*this).bytes) {
            return FactoryBase::<LocalFactory>::empty_trusted_byte_array::<LocalIsolate, LocalHeap>(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            );
        }
        let bytes_size = VectorWasmType::size(&raw const (*this).bytes) as u32;
        let table = FactoryBase::<LocalFactory>::new_trusted_byte_array(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            bytes_size,
            AllocationType::Trusted,
        );
        mem_copy(
            PrimitiveArrayBaseTrustedByteArray::begin(table.arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray)
                as *mut rt::c_void,
            VectorWasmType::data(&raw mut (*this).bytes) as *const rt::c_void,
            bytes_size as usize,
        );
        table
    }
}

pub unsafe fn check_args<Args1: Copy, Args2: Copy, Args3: Copy>(
    args: *mut BaselineAssembler,
    args_2: Args1,
    args_3: Args2,
    args_4: Args3,
) {
}

pub unsafe fn check_args_4<Args1: Copy>(args: *mut BaselineAssembler, args_2: Args1) {}

pub unsafe fn check_args_baseline_assembler_2<Args1: Copy, Args2: Copy>(
    args: *mut BaselineAssembler,
    args_2: Args1,
    args_3: Args2,
) {
}

pub unsafe fn check_args_3<Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy, Args6: Copy>(
    args: *mut BaselineAssembler,
    args_2: Args1,
    args_3: Args2,
    args_4: Args3,
    args_5: Args4,
    args_6: Args5,
    args_7: Args6,
) {
}

pub unsafe fn check_args_baseline_assembler<Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy>(
    args: *mut BaselineAssembler,
    args_2: Args1,
    args_3: Args2,
    args_4: Args3,
    args_5: Args4,
) {
}

pub unsafe fn check_args_register<Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy>(
    args: *mut BaselineAssembler,
    args_2: Register,
    args_3: Args2,
    args_4: Args3,
    args_5: Args4,
    args_6: Args5,
) {
}

pub unsafe fn check_args_u32(
    args: *mut BaselineAssembler,
    args_2: Register,
    args_3: register_x64::Register,
    args_4: u32,
    args_5: Register,
    args_6: TaggedTaggedIndex,
    args_7: RootIndex,
    args_8: RegisterList,
) {
}

pub unsafe fn check_args_2(args: *mut BaselineAssembler) {}

pub unsafe fn check_setting_doesnt_clobber_register(target: register_x64::Register) {}

pub unsafe fn check_setting_doesnt_clobber_register_3<Args0: Copy, Args1: Copy, Args2: Copy>(
    target: register_x64::Register,
    args: Args0,
    args_3: Args1,
    args_4: Args2,
) {
}

pub unsafe fn check_setting_doesnt_clobber<Args0: Copy, Args1: Copy>(
    target: register_x64::Register,
    args: Args0,
    args_3: Args1,
) {
}

pub unsafe fn check_setting_doesnt_clobber_2<Args0: Copy>(target: register_x64::Register, args: Args0) {}

pub unsafe fn check_setting_doesnt_clobber_3<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy>(
    target: register_x64::Register,
    args: Args0,
    args_3: Args1,
    args_4: Args2,
    args_5: Args3,
    args_6: Args4,
) {
}

pub unsafe fn check_setting_doesnt_clobber_register_2<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy>(
    target: register_x64::Register,
    args: Args0,
    args_3: Args1,
    args_4: Args2,
    args_5: Args3,
) {
}

pub unsafe fn check_setting_doesnt_clobber_tagged_index(
    target: register_x64::Register,
    args: register_x64::Register,
    args_3: u32,
    args_4: Register,
    args_5: TaggedTaggedIndex,
    args_6: RootIndex,
    args_7: RegisterList,
) {
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelperIsRegister_3<Descriptor, const ARG_INDEX: i32, Args0, Args1, Args2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0, Args1, Args2)>,
}

pub type ArgumentSettingHelperArrayDestructureDescriptor0 = ArgumentSettingHelperIsRegister_3<
    ArrayDestructureDescriptor,
    0,
    register_x64::Register,
    i32,
    register_x64::Register,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelperIsRegister_2<Descriptor, const ARG_INDEX: i32, Args0, Args1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0, Args1)>,
}

pub type ArgumentSettingHelperArrayDestructureDescriptor1 =
    ArgumentSettingHelperIsRegister_2<ArrayDestructureDescriptor, 1, i32, register_x64::Register>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper<Descriptor, const ARG_INDEX: i32, Args0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0)>,
}

pub type ArgumentSettingHelperArrayDestructureDescriptor2 =
    ArgumentSettingHelper<ArrayDestructureDescriptor, 2, register_x64::Register>;

pub type ArgumentSettingHelperBaselineLeaveFrameDescriptor0 =
    ArgumentSettingHelperIsRegister_2<BaselineLeaveFrameDescriptor, 0, i32, i32>;

pub type ArgumentSettingHelperBaselineLeaveFrameDescriptor1 =
    ArgumentSettingHelper<BaselineLeaveFrameDescriptor, 1, i32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelperIsRegister_5<Descriptor, const ARG_INDEX: i32, Args0, Args1, Args2, Args3, Args4, Args5>
{
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0, Args1, Args2, Args3, Args4, Args5)>,
}

pub type ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor0 = ArgumentSettingHelperIsRegister_5<
    BaselineOutOfLinePrologueDescriptor,
    0,
    register_x64::Register,
    register_x64::Register,
    register_x64::Register,
    i32,
    register_x64::Register,
    Handle<BytecodeArray>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelperIsRegister_4<Descriptor, const ARG_INDEX: i32, Args0, Args1, Args2, Args3, Args4> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0, Args1, Args2, Args3, Args4)>,
}

pub type ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor1 = ArgumentSettingHelperIsRegister_4<
    BaselineOutOfLinePrologueDescriptor,
    1,
    register_x64::Register,
    register_x64::Register,
    i32,
    register_x64::Register,
    Handle<BytecodeArray>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelperIsRegister<Descriptor, const ARG_INDEX: i32, Args0, Args1, Args2, Args3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0, Args1, Args2, Args3)>,
}

pub type ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor2 = ArgumentSettingHelperIsRegister<
    BaselineOutOfLinePrologueDescriptor,
    2,
    register_x64::Register,
    i32,
    register_x64::Register,
    Handle<BytecodeArray>,
>;

pub type ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor3 = ArgumentSettingHelperIsRegister_3<
    BaselineOutOfLinePrologueDescriptor,
    3,
    i32,
    register_x64::Register,
    Handle<BytecodeArray>,
>;

pub type ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor4 = ArgumentSettingHelperIsRegister_2<
    BaselineOutOfLinePrologueDescriptor,
    4,
    register_x64::Register,
    Handle<BytecodeArray>,
>;

pub type ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor5 =
    ArgumentSettingHelper<BaselineOutOfLinePrologueDescriptor, 5, Handle<BytecodeArray>>;

pub type ArgumentSettingHelperBinaryOpBaselineDescriptor0 =
    ArgumentSettingHelperIsRegister_3<BinaryOpBaselineDescriptor, 0, Register, register_x64::Register, u32>;

pub type ArgumentSettingHelperBinaryOpBaselineDescriptor1 =
    ArgumentSettingHelperIsRegister_2<BinaryOpBaselineDescriptor, 1, register_x64::Register, u32>;

pub type ArgumentSettingHelperBinaryOpBaselineDescriptor2 = ArgumentSettingHelper<BinaryOpBaselineDescriptor, 2, u32>;

pub type ArgumentSettingHelperBinaryOpWithEmbeddedFeedbackOffsetDescriptorSmi = ArgumentSettingHelperIsRegister_3<
    BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
    0,
    register_x64::Register,
    TaggedSmi,
    i32,
>;

pub type ArgumentSettingHelperBinaryOpWithEmbeddedFeedbackOffsetDescriptorRegister = ArgumentSettingHelperIsRegister_3<
    BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
    0,
    Register,
    register_x64::Register,
    i32,
>;

pub type ArgumentSettingHelperBinaryOpWithEmbeddedFeedbackOffsetDescriptorI32Register =
    ArgumentSettingHelperIsRegister_2<BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, register_x64::Register, i32>;

pub type ArgumentSettingHelperBinaryOpWithEmbeddedFeedbackOffsetDescriptorI32Smi =
    ArgumentSettingHelperIsRegister_2<BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, TaggedSmi, i32>;

pub type ArgumentSettingHelperBinaryOpWithEmbeddedFeedbackOffsetDescriptor =
    ArgumentSettingHelper<BinaryOpWithEmbeddedFeedbackOffsetDescriptor, 2, i32>;

pub type ArgumentSettingHelperCallTrampolineDescriptor0 =
    ArgumentSettingHelperIsRegister<CallTrampolineDescriptor, 0, register_x64::Register, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineDescriptor1 =
    ArgumentSettingHelperIsRegister_3<CallTrampolineDescriptor, 1, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32U32 = ArgumentSettingHelperIsRegister_5<
    CallTrampolineBaselineDescriptor,
    0,
    Register,
    u32,
    u32,
    RootIndex,
    Register,
    Register,
>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32U32_2 =
    ArgumentSettingHelperIsRegister_4<CallTrampolineBaselineDescriptor, 0, Register, u32, u32, RootIndex, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32U32_3 =
    ArgumentSettingHelperIsRegister_4<CallTrampolineBaselineDescriptor, 0, Register, u32, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32U32_4 =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 0, Register, u32, u32, RootIndex>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32U32_5 = ArgumentSettingHelperIsRegister_5<
    CallTrampolineBaselineDescriptor,
    0,
    Register,
    u32,
    u32,
    Register,
    Register,
    Register,
>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32U32_6 =
    ArgumentSettingHelperIsRegister_4<CallTrampolineBaselineDescriptor, 0, Register, u32, u32, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32U32_7 =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 0, Register, u32, u32, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32U32_8 =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 0, Register, u32, u32, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32RootIndex =
    ArgumentSettingHelperIsRegister_4<CallTrampolineBaselineDescriptor, 1, u32, u32, RootIndex, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32RootIndex_2 =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 1, u32, u32, RootIndex, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32RootIndex_3 =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 1, u32, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32RootIndex_4 =
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineDescriptor, 1, u32, u32, RootIndex>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32Register =
    ArgumentSettingHelperIsRegister_4<CallTrampolineBaselineDescriptor, 1, u32, u32, Register, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32Register_2 =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 1, u32, u32, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32Register_3 =
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineDescriptor, 1, u32, u32, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorU32RegisterList =
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineDescriptor, 1, u32, u32, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRootIndexRegister =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 2, u32, RootIndex, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRootIndexRegister_2 =
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineDescriptor, 2, u32, RootIndex, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRootIndexRegisterList =
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineDescriptor, 2, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRootIndex =
    ArgumentSettingHelperIsRegister_2<CallTrampolineBaselineDescriptor, 2, u32, RootIndex>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterU32 =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 2, u32, Register, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterU32_2 =
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineDescriptor, 2, u32, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterU32_3 =
    ArgumentSettingHelperIsRegister_2<CallTrampolineBaselineDescriptor, 2, u32, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterList2 =
    ArgumentSettingHelperIsRegister_2<CallTrampolineBaselineDescriptor, 2, u32, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorU32RootIndex = ArgumentSettingHelperIsRegister_4<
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
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineCompactDescriptor, 0, Register, u32, RootIndex>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorU32Register = ArgumentSettingHelperIsRegister_4<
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
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineCompactDescriptor, 0, Register, u32, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorU32RegisterList =
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineCompactDescriptor, 0, Register, u32, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRootIndexRegister =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineCompactDescriptor, 1, u32, RootIndex, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRootIndexRegister_2 =
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineCompactDescriptor, 1, u32, RootIndex, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRootIndexRegisterList =
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineCompactDescriptor, 1, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRootIndex =
    ArgumentSettingHelperIsRegister_2<CallTrampolineBaselineCompactDescriptor, 1, u32, RootIndex>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRegisterU32 =
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineCompactDescriptor, 1, u32, Register, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRegisterU32_2 =
    ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineCompactDescriptor, 1, u32, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRegisterU32_3 =
    ArgumentSettingHelperIsRegister_2<CallTrampolineBaselineCompactDescriptor, 1, u32, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRegisterList1 =
    ArgumentSettingHelperIsRegister_2<CallTrampolineBaselineCompactDescriptor, 1, u32, RegisterList>;

pub type ArgumentSettingHelperCallWithSpreadBaselineDescriptor0 =
    ArgumentSettingHelperIsRegister_4<CallWithSpreadBaselineDescriptor, 0, Register, u32, Register, u32, RegisterList>;

pub type ArgumentSettingHelperCallWithSpreadBaselineDescriptor1 =
    ArgumentSettingHelperIsRegister<CallWithSpreadBaselineDescriptor, 1, u32, Register, u32, RegisterList>;

pub type ArgumentSettingHelperCallWithSpreadBaselineDescriptor2 =
    ArgumentSettingHelperIsRegister_3<CallWithSpreadBaselineDescriptor, 2, Register, u32, RegisterList>;

pub type ArgumentSettingHelperCallWithSpreadBaselineDescriptor3 =
    ArgumentSettingHelperIsRegister_2<CallWithSpreadBaselineDescriptor, 3, u32, RegisterList>;

pub type ArgumentSettingHelperCloneObjectBaselineDescriptor0 =
    ArgumentSettingHelperIsRegister_3<CloneObjectBaselineDescriptor, 0, Register, TaggedSmi, TaggedTaggedIndex>;

pub type ArgumentSettingHelperCloneObjectBaselineDescriptor1 =
    ArgumentSettingHelperIsRegister_2<CloneObjectBaselineDescriptor, 1, TaggedSmi, TaggedTaggedIndex>;

pub type ArgumentSettingHelperCloneObjectBaselineDescriptor2 =
    ArgumentSettingHelper<CloneObjectBaselineDescriptor, 2, TaggedTaggedIndex>;

pub type ArgumentSettingHelperCompareBaselineDescriptor0 =
    ArgumentSettingHelperIsRegister_3<CompareBaselineDescriptor, 0, Register, register_x64::Register, u32>;

pub type ArgumentSettingHelperCompareBaselineDescriptor1 =
    ArgumentSettingHelperIsRegister_2<CompareBaselineDescriptor, 1, register_x64::Register, u32>;

pub type ArgumentSettingHelperCompareBaselineDescriptor2 = ArgumentSettingHelper<CompareBaselineDescriptor, 2, u32>;

pub type ArgumentSettingHelperCompareWithEmbeddedFeedbackOffsetDescriptor0 = ArgumentSettingHelperIsRegister_3<
    CompareWithEmbeddedFeedbackOffsetDescriptor,
    0,
    Register,
    register_x64::Register,
    i32,
>;

pub type ArgumentSettingHelperCompareWithEmbeddedFeedbackOffsetDescriptor1 =
    ArgumentSettingHelperIsRegister_2<CompareWithEmbeddedFeedbackOffsetDescriptor, 1, register_x64::Register, i32>;

pub type ArgumentSettingHelperCompareWithEmbeddedFeedbackOffsetDescriptor2 =
    ArgumentSettingHelper<CompareWithEmbeddedFeedbackOffsetDescriptor, 2, i32>;

pub type ArgumentSettingHelperConstructForwardAllArgsBaselineDescriptor0 = ArgumentSettingHelperIsRegister_3<
    ConstructForwardAllArgsBaselineDescriptor,
    0,
    Register,
    register_x64::Register,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperConstructForwardAllArgsBaselineDescriptor1 = ArgumentSettingHelperIsRegister_2<
    ConstructForwardAllArgsBaselineDescriptor,
    1,
    register_x64::Register,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperConstructForwardAllArgsBaselineDescriptor2 =
    ArgumentSettingHelper<ConstructForwardAllArgsBaselineDescriptor, 2, TaggedTaggedIndex>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelperConstructWithSpreadBaselineDescriptor0 {
    pub _empty: u8,
}

pub type ArgumentSettingHelperConstructWithSpreadBaselineDescriptor1 = ArgumentSettingHelperIsRegister_5<
    ConstructWithSpreadBaselineDescriptor,
    1,
    register_x64::Register,
    u32,
    Register,
    TaggedTaggedIndex,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelperConstructWithSpreadBaselineDescriptor2 = ArgumentSettingHelperIsRegister_4<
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

pub type ArgumentSettingHelperConstructWithSpreadBaselineDescriptor4 = ArgumentSettingHelperIsRegister_3<
    ConstructWithSpreadBaselineDescriptor,
    4,
    TaggedTaggedIndex,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelperConstructBaselineDescriptor0 = ArgumentSettingHelperIsRegister_5<
    ConstructBaselineDescriptor,
    0,
    Register,
    register_x64::Register,
    u32,
    u32,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelperConstructBaselineDescriptor1 = ArgumentSettingHelperIsRegister_4<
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
    ArgumentSettingHelperIsRegister_3<ConstructBaselineDescriptor, 3, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelperCopyDataPropertiesWithExcludedPropertiesOnStackDescriptor0 =
    ArgumentSettingHelperIsRegister_3<
        CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor,
        0,
        Register,
        i32,
        register_x64::Register,
    >;

pub type ArgumentSettingHelperCopyDataPropertiesWithExcludedPropertiesOnStackDescriptor1 =
    ArgumentSettingHelperIsRegister_2<
        CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor,
        1,
        i32,
        register_x64::Register,
    >;

pub type ArgumentSettingHelperCopyDataPropertiesWithExcludedPropertiesOnStackDescriptor2 =
    ArgumentSettingHelper<CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor, 2, register_x64::Register>;

pub type ArgumentSettingHelperCreateArrayFromSlowBoilerplateDescriptor0 = ArgumentSettingHelperIsRegister<
    CreateArrayFromSlowBoilerplateDescriptor,
    0,
    Operand,
    TaggedTaggedIndex,
    Handle<HeapObject>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateArrayFromSlowBoilerplateDescriptor1 = ArgumentSettingHelperIsRegister_3<
    CreateArrayFromSlowBoilerplateDescriptor,
    1,
    TaggedTaggedIndex,
    Handle<HeapObject>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateArrayFromSlowBoilerplateDescriptor2 =
    ArgumentSettingHelperIsRegister_2<CreateArrayFromSlowBoilerplateDescriptor, 2, Handle<HeapObject>, TaggedSmi>;

pub type ArgumentSettingHelperCreateArrayFromSlowBoilerplateDescriptor3 =
    ArgumentSettingHelper<CreateArrayFromSlowBoilerplateDescriptor, 3, TaggedSmi>;

pub type ArgumentSettingHelperCreateAsyncFromSyncIteratorBaselineDescriptor =
    ArgumentSettingHelper<CreateAsyncFromSyncIteratorBaselineDescriptor, 0, Register>;

pub type ArgumentSettingHelperCreateEmptyArrayLiteralDescriptor0 =
    ArgumentSettingHelperIsRegister_2<CreateEmptyArrayLiteralDescriptor, 0, Operand, TaggedTaggedIndex>;

pub type ArgumentSettingHelperCreateEmptyArrayLiteralDescriptor1 =
    ArgumentSettingHelper<CreateEmptyArrayLiteralDescriptor, 1, TaggedTaggedIndex>;

pub type ArgumentSettingHelperCreateIterResultObjectDescriptor0 =
    ArgumentSettingHelperIsRegister_2<CreateIterResultObjectDescriptor, 0, Register, RootIndex>;

pub type ArgumentSettingHelperCreateIterResultObjectDescriptor1 =
    ArgumentSettingHelper<CreateIterResultObjectDescriptor, 1, RootIndex>;

pub type ArgumentSettingHelperCreateObjectFromSlowBoilerplateDescriptor0 = ArgumentSettingHelperIsRegister<
    CreateObjectFromSlowBoilerplateDescriptor,
    0,
    Operand,
    TaggedTaggedIndex,
    Handle<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateObjectFromSlowBoilerplateDescriptor1 = ArgumentSettingHelperIsRegister_3<
    CreateObjectFromSlowBoilerplateDescriptor,
    1,
    TaggedTaggedIndex,
    Handle<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateObjectFromSlowBoilerplateDescriptor2 = ArgumentSettingHelperIsRegister_2<
    CreateObjectFromSlowBoilerplateDescriptor,
    2,
    Handle<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateObjectFromSlowBoilerplateDescriptor3 =
    ArgumentSettingHelper<CreateObjectFromSlowBoilerplateDescriptor, 3, TaggedSmi>;

pub type ArgumentSettingHelperCreateRegExpLiteralDescriptor0 = ArgumentSettingHelperIsRegister<
    CreateRegExpLiteralDescriptor,
    0,
    Operand,
    TaggedTaggedIndex,
    Handle<HeapObject>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateRegExpLiteralDescriptor1 = ArgumentSettingHelperIsRegister_3<
    CreateRegExpLiteralDescriptor,
    1,
    TaggedTaggedIndex,
    Handle<HeapObject>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateRegExpLiteralDescriptor2 =
    ArgumentSettingHelperIsRegister_2<CreateRegExpLiteralDescriptor, 2, Handle<HeapObject>, TaggedSmi>;

pub type ArgumentSettingHelperCreateRegExpLiteralDescriptor3 =
    ArgumentSettingHelper<CreateRegExpLiteralDescriptor, 3, TaggedSmi>;

pub type ArgumentSettingHelperCreateShallowArrayLiteralDescriptor0 = ArgumentSettingHelperIsRegister<
    CreateShallowArrayLiteralDescriptor,
    0,
    Operand,
    TaggedTaggedIndex,
    Handle<HeapObject>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateShallowArrayLiteralDescriptor1 = ArgumentSettingHelperIsRegister_3<
    CreateShallowArrayLiteralDescriptor,
    1,
    TaggedTaggedIndex,
    Handle<HeapObject>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateShallowArrayLiteralDescriptor2 =
    ArgumentSettingHelperIsRegister_2<CreateShallowArrayLiteralDescriptor, 2, Handle<HeapObject>, TaggedSmi>;

pub type ArgumentSettingHelperCreateShallowArrayLiteralDescriptor3 =
    ArgumentSettingHelper<CreateShallowArrayLiteralDescriptor, 3, TaggedSmi>;

pub type ArgumentSettingHelperCreateShallowObjectLiteralDescriptor0 = ArgumentSettingHelperIsRegister<
    CreateShallowObjectLiteralDescriptor,
    0,
    Operand,
    TaggedTaggedIndex,
    Handle<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateShallowObjectLiteralDescriptor1 = ArgumentSettingHelperIsRegister_3<
    CreateShallowObjectLiteralDescriptor,
    1,
    TaggedTaggedIndex,
    Handle<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateShallowObjectLiteralDescriptor2 = ArgumentSettingHelperIsRegister_2<
    CreateShallowObjectLiteralDescriptor,
    2,
    Handle<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type ArgumentSettingHelperCreateShallowObjectLiteralDescriptor3 =
    ArgumentSettingHelper<CreateShallowObjectLiteralDescriptor, 3, TaggedSmi>;

pub type ArgumentSettingHelperDefineKeyedOwnBaselineDescriptor0 = ArgumentSettingHelperIsRegister_4<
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

pub type ArgumentSettingHelperDefineKeyedOwnBaselineDescriptor2 = ArgumentSettingHelperIsRegister_3<
    DefineKeyedOwnBaselineDescriptor,
    2,
    register_x64::Register,
    TaggedSmi,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperDefineKeyedOwnBaselineDescriptor3 =
    ArgumentSettingHelperIsRegister_2<DefineKeyedOwnBaselineDescriptor, 3, TaggedSmi, TaggedTaggedIndex>;

pub type ArgumentSettingHelperDefineKeyedOwnBaselineDescriptor4 =
    ArgumentSettingHelper<DefineKeyedOwnBaselineDescriptor, 4, TaggedTaggedIndex>;

pub type ArgumentSettingHelperDeletePropertyDescriptor0 =
    ArgumentSettingHelperIsRegister_3<DeletePropertyDescriptor, 0, Register, register_x64::Register, TaggedSmi>;

pub type ArgumentSettingHelperDeletePropertyDescriptor1 =
    ArgumentSettingHelperIsRegister_2<DeletePropertyDescriptor, 1, register_x64::Register, TaggedSmi>;

pub type ArgumentSettingHelperDeletePropertyDescriptor2 = ArgumentSettingHelper<DeletePropertyDescriptor, 2, TaggedSmi>;

pub type ArgumentSettingHelperEnumeratedKeyedLoadBaselineDescriptor0 = ArgumentSettingHelperIsRegister_4<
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
    ArgumentSettingHelperIsRegister_3<EnumeratedKeyedLoadBaselineDescriptor, 2, Register, Register, TaggedTaggedIndex>;

pub type ArgumentSettingHelperEnumeratedKeyedLoadBaselineDescriptor3 =
    ArgumentSettingHelperIsRegister_2<EnumeratedKeyedLoadBaselineDescriptor, 3, Register, TaggedTaggedIndex>;

pub type ArgumentSettingHelperEnumeratedKeyedLoadBaselineDescriptor4 =
    ArgumentSettingHelper<EnumeratedKeyedLoadBaselineDescriptor, 4, TaggedTaggedIndex>;

pub type ArgumentSettingHelperFastNewClosureBaselineDescriptor0 = ArgumentSettingHelperIsRegister_2<
    FastNewClosureBaselineDescriptor,
    0,
    Handle<SharedFunctionInfo>,
    register_x64::Register,
>;

pub type ArgumentSettingHelperFastNewClosureBaselineDescriptor1 =
    ArgumentSettingHelper<FastNewClosureBaselineDescriptor, 1, register_x64::Register>;

pub type ArgumentSettingHelperFastNewFunctionContextEvalDescriptor0 =
    ArgumentSettingHelperIsRegister_2<FastNewFunctionContextEvalDescriptor, 0, Handle<ScopeInfo>, u32>;

pub type ArgumentSettingHelperFastNewFunctionContextEvalDescriptor1 =
    ArgumentSettingHelper<FastNewFunctionContextEvalDescriptor, 1, u32>;

pub type ArgumentSettingHelperFastNewFunctionContextFunctionDescriptor0 =
    ArgumentSettingHelperIsRegister_2<FastNewFunctionContextFunctionDescriptor, 0, Handle<ScopeInfo>, u32>;

pub type ArgumentSettingHelperFastNewFunctionContextFunctionDescriptor1 =
    ArgumentSettingHelper<FastNewFunctionContextFunctionDescriptor, 1, u32>;

pub type ArgumentSettingHelperFastNewFunctionContextFunctionWithCellsDescriptor0 =
    ArgumentSettingHelperIsRegister_2<FastNewFunctionContextFunctionWithCellsDescriptor, 0, Handle<ScopeInfo>, u32>;

pub type ArgumentSettingHelperFastNewFunctionContextFunctionWithCellsDescriptor1 =
    ArgumentSettingHelper<FastNewFunctionContextFunctionWithCellsDescriptor, 1, u32>;

pub type ArgumentSettingHelperFastNewRestArgumentsDescriptor =
    ArgumentSettingHelper<FastNewRestArgumentsDescriptor, 0, Operand>;

pub type ArgumentSettingHelperFastNewSloppyArgumentsDescriptor =
    ArgumentSettingHelper<FastNewSloppyArgumentsDescriptor, 0, Operand>;

pub type ArgumentSettingHelperFastNewStrictArgumentsDescriptor =
    ArgumentSettingHelper<FastNewStrictArgumentsDescriptor, 0, Operand>;

pub type ArgumentSettingHelperFindNonDefaultConstructorOrConstructDescriptor0 =
    ArgumentSettingHelperIsRegister_2<FindNonDefaultConstructorOrConstructDescriptor, 0, Register, Register>;

pub type ArgumentSettingHelperFindNonDefaultConstructorOrConstructDescriptor1 =
    ArgumentSettingHelper<FindNonDefaultConstructorOrConstructDescriptor, 1, Register>;

pub type ArgumentSettingHelperForInEnumerateDescriptor = ArgumentSettingHelper<ForInEnumerateDescriptor, 0, Register>;

pub type ArgumentSettingHelperForInNextDescriptor0 =
    ArgumentSettingHelperIsRegister_5<ForInNextDescriptor, 0, u32, Register, Register, Register, Register, Operand>;

pub type ArgumentSettingHelperForInNextDescriptor1 =
    ArgumentSettingHelperIsRegister_4<ForInNextDescriptor, 1, Register, Register, Register, Register, Operand>;

pub type ArgumentSettingHelperForInNextDescriptor2 =
    ArgumentSettingHelperIsRegister<ForInNextDescriptor, 2, Register, Register, Register, Operand>;

pub type ArgumentSettingHelperForInNextDescriptor3 =
    ArgumentSettingHelperIsRegister_3<ForInNextDescriptor, 3, Register, Register, Operand>;

pub type ArgumentSettingHelperForInNextDescriptor4 =
    ArgumentSettingHelperIsRegister_2<ForInNextDescriptor, 4, Register, Operand>;

pub type ArgumentSettingHelperForInPrepareDescriptor0 =
    ArgumentSettingHelperIsRegister_3<ForInPrepareDescriptor, 0, register_x64::Register, TaggedTaggedIndex, Operand>;

pub type ArgumentSettingHelperForInPrepareDescriptor1 =
    ArgumentSettingHelperIsRegister_2<ForInPrepareDescriptor, 1, TaggedTaggedIndex, Operand>;

pub type ArgumentSettingHelperForInPrepareDescriptor2 = ArgumentSettingHelper<ForInPrepareDescriptor, 2, Operand>;

pub type ArgumentSettingHelperForOfNextBaselineDescriptor0 = ArgumentSettingHelperIsRegister_3<
    ForOfNextBaselineDescriptor,
    0,
    register_x64::Register,
    register_x64::Register,
    TaggedSmi,
>;

pub type ArgumentSettingHelperForOfNextBaselineDescriptor1 =
    ArgumentSettingHelperIsRegister_2<ForOfNextBaselineDescriptor, 1, register_x64::Register, TaggedSmi>;

pub type ArgumentSettingHelperForOfNextBaselineDescriptor2 =
    ArgumentSettingHelper<ForOfNextBaselineDescriptor, 2, TaggedSmi>;

pub type ArgumentSettingHelperGetIteratorBaselineDescriptor0 =
    ArgumentSettingHelperIsRegister_3<GetIteratorBaselineDescriptor, 0, Register, TaggedTaggedIndex, TaggedTaggedIndex>;

pub type ArgumentSettingHelperGetIteratorBaselineDescriptor1 =
    ArgumentSettingHelperIsRegister_2<GetIteratorBaselineDescriptor, 1, TaggedTaggedIndex, TaggedTaggedIndex>;

pub type ArgumentSettingHelperGetIteratorBaselineDescriptor2 =
    ArgumentSettingHelper<GetIteratorBaselineDescriptor, 2, TaggedTaggedIndex>;

pub type ArgumentSettingHelperGetTemplateObjectDescriptor0 = ArgumentSettingHelperIsRegister<
    GetTemplateObjectDescriptor,
    0,
    Handle<SharedFunctionInfo>,
    Handle<HeapObject>,
    u32,
    Operand,
>;

pub type ArgumentSettingHelperGetTemplateObjectDescriptor1 =
    ArgumentSettingHelperIsRegister_3<GetTemplateObjectDescriptor, 1, Handle<HeapObject>, u32, Operand>;

pub type ArgumentSettingHelperGetTemplateObjectDescriptor2 =
    ArgumentSettingHelperIsRegister_2<GetTemplateObjectDescriptor, 2, u32, Operand>;

pub type ArgumentSettingHelperGetTemplateObjectDescriptor3 =
    ArgumentSettingHelper<GetTemplateObjectDescriptor, 3, Operand>;

pub type ArgumentSettingHelperIncBlockCounterDescriptor0 =
    ArgumentSettingHelperIsRegister_2<IncBlockCounterDescriptor, 0, Operand, TaggedSmi>;

pub type ArgumentSettingHelperIncBlockCounterDescriptor1 =
    ArgumentSettingHelper<IncBlockCounterDescriptor, 1, TaggedSmi>;

pub type ArgumentSettingHelperIterableToListWithSymbolLookupDescriptor =
    ArgumentSettingHelper<IterableToListWithSymbolLookupDescriptor, 0, register_x64::Register>;

pub type ArgumentSettingHelperKeyedHasICBaselineDescriptor0 = ArgumentSettingHelperIsRegister_3<
    KeyedHasICBaselineDescriptor,
    0,
    register_x64::Register,
    Register,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperKeyedHasICBaselineDescriptor1 =
    ArgumentSettingHelperIsRegister_2<KeyedHasICBaselineDescriptor, 1, Register, TaggedTaggedIndex>;

pub type ArgumentSettingHelperKeyedHasICBaselineDescriptor2 =
    ArgumentSettingHelper<KeyedHasICBaselineDescriptor, 2, TaggedTaggedIndex>;

pub type ArgumentSettingHelperKeyedLoadBaselineDescriptor0 = ArgumentSettingHelperIsRegister_3<
    KeyedLoadBaselineDescriptor,
    0,
    Register,
    register_x64::Register,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperKeyedLoadBaselineDescriptor1 =
    ArgumentSettingHelperIsRegister_2<KeyedLoadBaselineDescriptor, 1, register_x64::Register, TaggedTaggedIndex>;

pub type ArgumentSettingHelperKeyedLoadBaselineDescriptor2 =
    ArgumentSettingHelper<KeyedLoadBaselineDescriptor, 2, TaggedTaggedIndex>;

pub type ArgumentSettingHelperLoadBaselineDescriptor0 =
    ArgumentSettingHelperIsRegister_3<LoadBaselineDescriptor, 0, Register, Handle<Name>, TaggedTaggedIndex>;

pub type ArgumentSettingHelperLoadBaselineDescriptor1 =
    ArgumentSettingHelperIsRegister_2<LoadBaselineDescriptor, 1, Handle<Name>, TaggedTaggedIndex>;

pub type ArgumentSettingHelperLoadBaselineDescriptor2 =
    ArgumentSettingHelper<LoadBaselineDescriptor, 2, TaggedTaggedIndex>;

pub type ArgumentSettingHelperLoadFromContextCellDescriptor0 = ArgumentSettingHelperIsRegister_3<
    LoadFromContextCellDescriptor,
    0,
    register_x64::Register,
    register_x64::Register,
    TaggedSmi,
>;

pub type ArgumentSettingHelperLoadFromContextCellDescriptor1 =
    ArgumentSettingHelperIsRegister_2<LoadFromContextCellDescriptor, 1, register_x64::Register, TaggedSmi>;

pub type ArgumentSettingHelperLoadFromContextCellDescriptor2 =
    ArgumentSettingHelper<LoadFromContextCellDescriptor, 2, TaggedSmi>;

pub type ArgumentSettingHelperLoadGlobalBaselineDescriptor0 =
    ArgumentSettingHelperIsRegister_2<LoadGlobalBaselineDescriptor, 0, Handle<Name>, TaggedTaggedIndex>;

pub type ArgumentSettingHelperLoadGlobalBaselineDescriptor1 =
    ArgumentSettingHelper<LoadGlobalBaselineDescriptor, 1, TaggedTaggedIndex>;

pub type ArgumentSettingHelperLoadWithReceiverBaselineDescriptor0 = ArgumentSettingHelperIsRegister<
    LoadWithReceiverBaselineDescriptor,
    0,
    Register,
    register_x64::Register,
    Handle<Name>,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperLoadWithReceiverBaselineDescriptor1 = ArgumentSettingHelperIsRegister_3<
    LoadWithReceiverBaselineDescriptor,
    1,
    register_x64::Register,
    Handle<Name>,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperLoadWithReceiverBaselineDescriptor2 =
    ArgumentSettingHelperIsRegister_2<LoadWithReceiverBaselineDescriptor, 2, Handle<Name>, TaggedTaggedIndex>;

pub type ArgumentSettingHelperLoadWithReceiverBaselineDescriptor3 =
    ArgumentSettingHelper<LoadWithReceiverBaselineDescriptor, 3, TaggedTaggedIndex>;

pub type ArgumentSettingHelperLookupBaselineDescriptor0 =
    ArgumentSettingHelperIsRegister_3<LookupBaselineDescriptor, 0, Handle<Name>, TaggedTaggedIndex, TaggedTaggedIndex>;

pub type ArgumentSettingHelperLookupBaselineDescriptor1 =
    ArgumentSettingHelperIsRegister_2<LookupBaselineDescriptor, 1, TaggedTaggedIndex, TaggedTaggedIndex>;

pub type ArgumentSettingHelperLookupBaselineDescriptor2 =
    ArgumentSettingHelper<LookupBaselineDescriptor, 2, TaggedTaggedIndex>;

pub type ArgumentSettingHelperOnStackReplacementDescriptor0 =
    ArgumentSettingHelperIsRegister_2<OnStackReplacementDescriptor, 0, register_x64::Register, register_x64::Register>;

pub type ArgumentSettingHelperOnStackReplacementDescriptor1 =
    ArgumentSettingHelper<OnStackReplacementDescriptor, 1, register_x64::Register>;

pub type ArgumentSettingHelperResumeGeneratorBaselineDescriptor0 =
    ArgumentSettingHelperIsRegister_2<ResumeGeneratorBaselineDescriptor, 0, register_x64::Register, i32>;

pub type ArgumentSettingHelperResumeGeneratorBaselineDescriptor1 =
    ArgumentSettingHelper<ResumeGeneratorBaselineDescriptor, 1, i32>;

pub type ArgumentSettingHelperStoreBaselineDescriptor0Name = ArgumentSettingHelperIsRegister<
    StoreBaselineDescriptor,
    0,
    Register,
    Handle<Name>,
    register_x64::Register,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperStoreBaselineDescriptor0Register = ArgumentSettingHelperIsRegister<
    StoreBaselineDescriptor,
    0,
    Register,
    register_x64::Register,
    register_x64::Register,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperStoreBaselineDescriptor0Register_2 = ArgumentSettingHelperIsRegister<
    StoreBaselineDescriptor,
    0,
    Register,
    Register,
    register_x64::Register,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperStoreBaselineDescriptor1Name = ArgumentSettingHelperIsRegister_3<
    StoreBaselineDescriptor,
    1,
    Handle<Name>,
    register_x64::Register,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperStoreBaselineDescriptor1Register = ArgumentSettingHelperIsRegister_3<
    StoreBaselineDescriptor,
    1,
    register_x64::Register,
    register_x64::Register,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperStoreBaselineDescriptor1Register_2 =
    ArgumentSettingHelperIsRegister_3<StoreBaselineDescriptor, 1, Register, register_x64::Register, TaggedTaggedIndex>;

pub type ArgumentSettingHelperStoreBaselineDescriptor2 =
    ArgumentSettingHelperIsRegister_2<StoreBaselineDescriptor, 2, register_x64::Register, TaggedTaggedIndex>;

pub type ArgumentSettingHelperStoreBaselineDescriptor3 =
    ArgumentSettingHelper<StoreBaselineDescriptor, 3, TaggedTaggedIndex>;

pub type ArgumentSettingHelperStoreContextElementBaselineDescriptor0 = ArgumentSettingHelperIsRegister<
    StoreContextElementBaselineDescriptor,
    0,
    register_x64::Register,
    register_x64::Register,
    TaggedSmi,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperStoreContextElementBaselineDescriptor1 = ArgumentSettingHelperIsRegister_3<
    StoreContextElementBaselineDescriptor,
    1,
    register_x64::Register,
    TaggedSmi,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperStoreContextElementBaselineDescriptor2 =
    ArgumentSettingHelperIsRegister_2<StoreContextElementBaselineDescriptor, 2, TaggedSmi, TaggedTaggedIndex>;

pub type ArgumentSettingHelperStoreContextElementBaselineDescriptor3 =
    ArgumentSettingHelper<StoreContextElementBaselineDescriptor, 3, TaggedTaggedIndex>;

pub type ArgumentSettingHelperStoreCurrentContextElementBaselineDescriptor0 = ArgumentSettingHelperIsRegister_2<
    StoreCurrentContextElementBaselineDescriptor,
    0,
    register_x64::Register,
    TaggedSmi,
>;

pub type ArgumentSettingHelperStoreCurrentContextElementBaselineDescriptor1 =
    ArgumentSettingHelper<StoreCurrentContextElementBaselineDescriptor, 1, TaggedSmi>;

pub type ArgumentSettingHelperStoreGlobalBaselineDescriptor0 = ArgumentSettingHelperIsRegister_3<
    StoreGlobalBaselineDescriptor,
    0,
    Handle<Name>,
    register_x64::Register,
    TaggedTaggedIndex,
>;

pub type ArgumentSettingHelperStoreGlobalBaselineDescriptor1 =
    ArgumentSettingHelperIsRegister_2<StoreGlobalBaselineDescriptor, 1, register_x64::Register, TaggedTaggedIndex>;

pub type ArgumentSettingHelperStoreGlobalBaselineDescriptor2 =
    ArgumentSettingHelper<StoreGlobalBaselineDescriptor, 2, TaggedTaggedIndex>;

pub type ArgumentSettingHelperSuspendGeneratorBaselineDescriptor0 =
    ArgumentSettingHelperIsRegister<SuspendGeneratorBaselineDescriptor, 0, register_x64::Register, i32, i32, i32>;

pub type ArgumentSettingHelperSuspendGeneratorBaselineDescriptor1 =
    ArgumentSettingHelperIsRegister_3<SuspendGeneratorBaselineDescriptor, 1, i32, i32, i32>;

pub type ArgumentSettingHelperSuspendGeneratorBaselineDescriptor2 =
    ArgumentSettingHelperIsRegister_2<SuspendGeneratorBaselineDescriptor, 2, i32, i32>;

pub type ArgumentSettingHelperSuspendGeneratorBaselineDescriptor3 =
    ArgumentSettingHelper<SuspendGeneratorBaselineDescriptor, 3, i32>;

pub type ArgumentSettingHelperToBooleanDescriptor =
    ArgumentSettingHelper<ToBooleanDescriptor, 0, register_x64::Register>;

pub type ArgumentSettingHelperToBooleanForBaselineJumpDescriptor =
    ArgumentSettingHelper<ToBooleanForBaselineJumpDescriptor, 0, register_x64::Register>;

pub type ArgumentSettingHelperToNameDescriptor = ArgumentSettingHelper<ToNameDescriptor, 0, register_x64::Register>;

pub type ArgumentSettingHelperToObjectDescriptor = ArgumentSettingHelper<ToObjectDescriptor, 0, register_x64::Register>;

pub type ArgumentSettingHelperToStringDescriptor = ArgumentSettingHelper<ToStringDescriptor, 0, register_x64::Register>;

pub type ArgumentSettingHelperTypeConversionBaselineDescriptor0 =
    ArgumentSettingHelperIsRegister_2<TypeConversionBaselineDescriptor, 0, register_x64::Register, u32>;

pub type ArgumentSettingHelperTypeConversionBaselineDescriptor1 =
    ArgumentSettingHelper<TypeConversionBaselineDescriptor, 1, u32>;

pub type ArgumentSettingHelperUnaryOpBaselineDescriptor0 =
    ArgumentSettingHelperIsRegister_2<UnaryOpBaselineDescriptor, 0, register_x64::Register, u32>;

pub type ArgumentSettingHelperUnaryOpBaselineDescriptor1 = ArgumentSettingHelper<UnaryOpBaselineDescriptor, 1, u32>;

pub type ArgumentSettingHelperUnaryOpWithEmbeddedFeedbackOffsetDescriptor0 =
    ArgumentSettingHelperIsRegister_2<UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 0, register_x64::Register, i32>;

pub type ArgumentSettingHelperUnaryOpWithEmbeddedFeedbackOffsetDescriptor1 =
    ArgumentSettingHelper<UnaryOpWithEmbeddedFeedbackOffsetDescriptor, 1, i32>;

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy, Args1: Copy, Args2: Copy>
    ArgumentSettingHelperIsRegister_3<Descriptor, ARG_INDEX, Args0, Args1, Args2>
{
    #[inline]
    pub unsafe fn set_baseline_assembler<T: Copy, U: Copy, const N: i32, V: Copy>(
        masm: *mut BaselineAssembler,
        arg: Args0,
        args: Args1,
        args_4: Args2,
    ) where
        BaselineAssembler: Move<Args0>,
        T: Set_5<Args1, Args2, U, N, V>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber::<Args1, Args2>(target, args, args_4);
        <BaselineAssembler as Move<Args0>>::move_(masm, target, arg);
        <T as Set_5<Args1, Args2, U, N, V>>::set(masm, args, args_4);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy, Args1: Copy>
    ArgumentSettingHelperIsRegister_2<Descriptor, ARG_INDEX, Args0, Args1>
{
    #[inline]
    pub unsafe fn set<T: Copy, const N: i32, U: Copy>(masm: *mut BaselineAssembler, arg: Args0, args: Args1)
    where
        BaselineAssembler: Move<Args0>,
        T: Set_2<Args1, N, U>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_2::<Args1>(target, args);
        <BaselineAssembler as Move<Args0>>::move_(masm, target, arg);
        <T as Set_2<Args1, N, U>>::set(masm, args);
    }

    #[inline]
    pub unsafe fn set_5<const N: i32>(masm: *mut BaselineAssembler, arg: Args0, args: Args1)
    where
        Descriptor: Registers<5>,
        BaselineAssembler: Move<Args0> + Move<Args1>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter_i32_6(ARG_INDEX);
        check_setting_doesnt_clobber_2::<Args1>(target, args);
        <BaselineAssembler as Move<Args0>>::move_(masm, target, arg);
        ArgumentSettingHelper::<Descriptor, N, Args1>::set_4(masm, args);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy> ArgumentSettingHelper<Descriptor, ARG_INDEX, Args0> {
    #[inline]
    pub unsafe fn set(masm: *mut BaselineAssembler, arg: Args0)
    where
        BaselineAssembler: Move<Args0>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_register(target);
        <BaselineAssembler as Move<Args0>>::move_(masm, target, arg);
    }

    #[inline]
    pub unsafe fn set_4(masm: *mut BaselineAssembler, arg: Args0)
    where
        Descriptor: Registers<5>,
        BaselineAssembler: Move<Args0>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter_i32_6(ARG_INDEX);
        check_setting_doesnt_clobber_register(target);
        <BaselineAssembler as Move<Args0>>::move_(masm, target, arg);
    }
}

impl ArgumentSettingHelperBaselineLeaveFrameDescriptor0 {
    #[inline]
    pub unsafe fn set_0(masm: *mut BaselineAssembler, arg: i32, args: i32) {
        let target = StaticCallInterfaceDescriptor::<BaselineLeaveFrameDescriptor>::get_register_parameter_i32_2(0);
        check_setting_doesnt_clobber_2::<i32>(target, args);
        BaselineAssembler::move_i32(masm, target, arg);
        ArgumentSettingHelperBaselineLeaveFrameDescriptor1::set_2(masm, args);
    }
}

impl<Descriptor: Copy, Args0: Copy> ArgumentSettingHelper<Descriptor, 1, Args0> {
    #[inline]
    pub unsafe fn set_2(masm: *mut BaselineAssembler, arg: Args0)
    where
        Descriptor: Registers<2>,
        BaselineAssembler: Move<Args0>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter_i32_2(1);
        check_setting_doesnt_clobber_register(target);
        <BaselineAssembler as Move<Args0>>::move_(masm, target, arg);
    }
}

impl ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor0 {
    #[inline]
    pub unsafe fn set_baseline_out_of_line_prologue_descriptor(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: register_x64::Register,
        args_4: register_x64::Register,
        args_5: i32,
        args_6: register_x64::Register,
        args_7: Handle<BytecodeArray>,
    ) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::get_register_parameter_baseline_out_of_line_prologue_descriptor(0);
        check_setting_doesnt_clobber_3::<
            register_x64::Register,
            register_x64::Register,
            i32,
            register_x64::Register,
            Handle<BytecodeArray>,
        >(target, args, args_4, args_5, args_6, args_7);
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor1::set_i32(masm, args, args_4, args_5, args_6, args_7);
    }
}

impl ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor1 {
    #[inline]
    pub unsafe fn set_i32(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: register_x64::Register,
        args_4: i32,
        args_5: register_x64::Register,
        args_6: Handle<BytecodeArray>,
    ) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::get_register_parameter_baseline_out_of_line_prologue_descriptor(1);
        check_setting_doesnt_clobber_register_2::<
            register_x64::Register,
            i32,
            register_x64::Register,
            Handle<BytecodeArray>,
        >(target, args, args_4, args_5, args_6);
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor2::set_2(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor2 {
    #[inline]
    pub unsafe fn set_2(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: i32,
        args_4: register_x64::Register,
        args_5: Handle<BytecodeArray>,
    ) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::get_register_parameter_baseline_out_of_line_prologue_descriptor(2);
        check_setting_doesnt_clobber_register_3::<i32, register_x64::Register, Handle<BytecodeArray>>(
            target, args, args_4, args_5,
        );
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor3::set_baseline_out_of_line_prologue_descriptor(
            masm, args, args_4, args_5,
        );
    }
}

impl ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor3 {
    #[inline]
    pub unsafe fn set_baseline_out_of_line_prologue_descriptor(
        masm: *mut BaselineAssembler,
        arg: i32,
        args: register_x64::Register,
        args_4: Handle<BytecodeArray>,
    ) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::get_register_parameter_baseline_out_of_line_prologue_descriptor(3);
        check_setting_doesnt_clobber::<register_x64::Register, Handle<BytecodeArray>>(target, args, args_4);
        BaselineAssembler::move_i32(masm, target, arg);
        ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor4::set_4(masm, args, args_4);
    }
}

impl ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor4 {
    #[inline]
    pub unsafe fn set_4(masm: *mut BaselineAssembler, arg: register_x64::Register, args: Handle<BytecodeArray>) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::get_register_parameter_baseline_out_of_line_prologue_descriptor(4);
        check_setting_doesnt_clobber_2::<Handle<BytecodeArray>>(target, args);
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor5::set_5(masm, args);
    }
}

impl ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor5 {
    #[inline]
    pub unsafe fn set_5(masm: *mut BaselineAssembler, arg: Handle<BytecodeArray>) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::get_register_parameter_baseline_out_of_line_prologue_descriptor(5);
        check_setting_doesnt_clobber_register(target);
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<BytecodeArray>(arg));
    }
}

impl<Descriptor: Copy> ArgumentSettingHelperIsRegister_3<Descriptor, 0, Register, register_x64::Register, u32> {
    #[inline]
    pub unsafe fn set_baseline_assembler_register_u32(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: register_x64::Register,
        args_4: u32,
    ) where
        Descriptor: Registers<3>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter_i32_3(0);
        check_setting_doesnt_clobber::<register_x64::Register, u32>(target, args, args_4);
        BaselineAssembler::move_(masm, target, arg);
        ArgumentSettingHelperIsRegister_2::<Descriptor, 1, register_x64::Register, u32>::set_register(
            masm, args, args_4,
        );
    }
}

impl<Descriptor: Copy> ArgumentSettingHelperIsRegister_2<Descriptor, 1, register_x64::Register, u32> {
    #[inline]
    pub unsafe fn set_register(masm: *mut BaselineAssembler, arg: register_x64::Register, args: u32)
    where
        Descriptor: Registers<3>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter_i32_3(1);
        check_setting_doesnt_clobber_2::<u32>(target, args);
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelper::<Descriptor, 2, u32>::set_u32(masm, args);
    }
}

impl<Descriptor: Copy> ArgumentSettingHelper<Descriptor, 2, u32> {
    #[inline]
    pub unsafe fn set_u32(masm: *mut BaselineAssembler, arg: u32)
    where
        Descriptor: Registers<3>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter_i32_3(2);
        check_setting_doesnt_clobber_register(target);
        BaselineAssembler::move_i32(masm, target, arg as i32);
    }
}

impl<Descriptor: Copy, Args0: Copy, Args1: Copy, Args2: Copy>
    ArgumentSettingHelperIsRegister_3<Descriptor, 0, Args0, Args1, Args2>
{
    #[inline]
    pub unsafe fn set_baseline_assembler_register(masm: *mut BaselineAssembler, arg: Args0, args: Args1, args_4: Args2)
    where
        Descriptor: Registers<3>,
        BaselineAssembler: Move<Args0> + Move<Args1> + Move<Args2>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter_i32_3(0);
        check_setting_doesnt_clobber::<Args1, Args2>(target, args, args_4);
        <BaselineAssembler as Move<Args0>>::move_(masm, target, arg);
        ArgumentSettingHelperIsRegister_2::<Descriptor, 1, Args1, Args2>::set_3(masm, args, args_4);
    }
}

impl<Descriptor: Copy, Args0: Copy, Args1: Copy> ArgumentSettingHelperIsRegister_2<Descriptor, 1, Args0, Args1> {
    #[inline]
    pub unsafe fn set_3(masm: *mut BaselineAssembler, arg: Args0, args: Args1)
    where
        Descriptor: Registers<3>,
        BaselineAssembler: Move<Args0> + Move<Args1>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter_i32_3(1);
        check_setting_doesnt_clobber_2::<Args1>(target, args);
        <BaselineAssembler as Move<Args0>>::move_(masm, target, arg);
        ArgumentSettingHelper::<Descriptor, 2, Args1>::set_3(masm, args);
    }
}

impl<Descriptor: Copy, Args0: Copy> ArgumentSettingHelper<Descriptor, 2, Args0> {
    #[inline]
    pub unsafe fn set_3(masm: *mut BaselineAssembler, arg: Args0)
    where
        Descriptor: Registers<3>,
        BaselineAssembler: Move<Args0>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter_i32_3(2);
        check_setting_doesnt_clobber_register(target);
        <BaselineAssembler as Move<Args0>>::move_(masm, target, arg);
    }
}

impl ArgumentSettingHelperCallTrampolineDescriptor0 {
    #[inline]
    pub unsafe fn set_0(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: u32,
        args_4: RootIndex,
        args_5: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<CallTrampolineDescriptor>::get_register_parameter_i32_2(0);
        check_setting_doesnt_clobber_register_3::<u32, RootIndex, RegisterList>(target, args, args_4, args_5);
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelperCallTrampolineDescriptor1::set_call_trampoline_descriptor(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelperCallTrampolineDescriptor1 {
    #[inline]
    pub unsafe fn set_call_trampoline_descriptor(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: RootIndex,
        args_4: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<CallTrampolineDescriptor>::get_register_parameter_i32_2(1);
        check_setting_doesnt_clobber::<RootIndex, RegisterList>(target, args, args_4);
        BaselineAssembler::move_i32(masm, target, arg as i32);
        ArgumentSettingHelperCallTrampolineDescriptor2::set::<
            { CallTrampolineDescriptor::STACK_ARGUMENT_ORDER as i32 },
            PushHelperRegisterList,
        >(masm, args, args_4);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy, Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy>
    ArgumentSettingHelperIsRegister_5<Descriptor, ARG_INDEX, Args0, u32, Args2, Args3, Args4, Args5>
{
    #[inline]
    pub unsafe fn set<const N: i32, const M: i32>(
        masm: *mut BaselineAssembler,
        arg: Args0,
        args: u32,
        args_4: Args2,
        args_5: Args3,
        args_6: Args4,
        args_7: Args5,
    ) where
        BaselineAssembler: Move<Args0>,
        ArgumentSettingHelperIsRegister<Descriptor, M, Args2, Args3, Args4, Args5>: Set<Args2, Args3, Args4, Args5, ()>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_3::<u32, Args2, Args3, Args4, Args5>(target, args, args_4, args_5, args_6, args_7);
        <BaselineAssembler as Move<Args0>>::move_(masm, target, arg);
        ArgumentSettingHelperIsRegister_4::<Descriptor, N, u32, Args2, Args3, Args4, Args5>::set_u32::<M>(
            masm, args, args_4, args_5, args_6, args_7,
        );
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy>
    ArgumentSettingHelperIsRegister_4<Descriptor, ARG_INDEX, Register, Args1, Args2, Args3, Args4>
{
    #[inline]
    pub unsafe fn set<const N: i32, T: Copy>(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Args1,
        args_4: Args2,
        args_5: Args3,
        args_6: Args4,
    ) where
        ArgumentSettingHelperIsRegister<Descriptor, N, Args1, Args2, Args3, Args4>: Set<Args1, Args2, Args3, Args4, T>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_register_2::<Args1, Args2, Args3, Args4>(target, args, args_4, args_5, args_6);
        BaselineAssembler::move_(masm, target, arg);
        <ArgumentSettingHelperIsRegister<Descriptor, N, Args1, Args2, Args3, Args4> as Set<
            Args1,
            Args2,
            Args3,
            Args4,
            T,
        >>::set(masm, args, args_4, args_5, args_6);
    }
}

impl<Args3: Copy> ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 0, Register, u32, u32, Args3> {
    #[inline]
    pub unsafe fn set_register_u32_u32<T: Copy>(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: u32,
        args_5: Args3,
    ) where
        T: Push<Args3> + PushReverse<Args3>,
    {
        let target = StaticCallInterfaceDescriptor::<CallTrampolineBaselineDescriptor>::get_register_parameter(0);
        check_setting_doesnt_clobber_register_3::<u32, u32, Args3>(target, args, args_4, args_5);
        BaselineAssembler::move_(masm, target, arg);
        ArgumentSettingHelperIsRegister_3::<CallTrampolineBaselineDescriptor, 1, u32, u32, Args3>::set_baseline_assembler_u32_u32::<T>(masm, args, args_4, args_5);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy>
    ArgumentSettingHelperIsRegister_4<Descriptor, ARG_INDEX, u32, Args1, Args2, Args3, Args4>
{
    #[inline]
    pub unsafe fn set_u32<const N: i32>(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: Args1,
        args_4: Args2,
        args_5: Args3,
        args_6: Args4,
    ) where
        ArgumentSettingHelperIsRegister<Descriptor, N, Args1, Args2, Args3, Args4>: Set<Args1, Args2, Args3, Args4, ()>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_register_2::<Args1, Args2, Args3, Args4>(target, args, args_4, args_5, args_6);
        BaselineAssembler::move_i32(masm, target, arg as i32);
        <ArgumentSettingHelperIsRegister<Descriptor, N, Args1, Args2, Args3, Args4> as Set<
            Args1,
            Args2,
            Args3,
            Args4,
            (),
        >>::set(masm, args, args_4, args_5, args_6);
    }
}

impl<Args2: Copy, Args3: Copy>
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 1, u32, u32, Args2, Args3>
{
    #[inline]
    pub unsafe fn set_u32_u32<T: Copy>(masm: *mut BaselineAssembler, arg: u32, args: u32, args_4: Args2, args_5: Args3)
    where
        PushHelper<Args2>: Push<Args2>,
        T: Push<Args3> + PushReverse<Args3>,
        *mut MacroAssembler: PushSingle<Args2>,
    {
        let target = StaticCallInterfaceDescriptor::<CallTrampolineBaselineDescriptor>::get_register_parameter(1);
        check_setting_doesnt_clobber_register_3::<u32, Args2, Args3>(target, args, args_4, args_5);
        BaselineAssembler::move_i32(masm, target, arg as i32);
        ArgumentSettingHelperIsRegister_3::<CallTrampolineBaselineDescriptor, 2, u32, Args2, Args3>::set_baseline_assembler_u32::<3, { CallTrampolineBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 }, T>(masm, args, args_4, args_5);
    }
}

impl<Args2: Copy> ArgumentSettingHelperIsRegister_3<CallTrampolineBaselineDescriptor, 1, u32, u32, Args2> {
    #[inline]
    pub unsafe fn set_baseline_assembler_u32_u32<T: Copy>(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: u32,
        args_4: Args2,
    ) where
        T: Push<Args2> + PushReverse<Args2>,
    {
        let target = StaticCallInterfaceDescriptor::<CallTrampolineBaselineDescriptor>::get_register_parameter(1);
        check_setting_doesnt_clobber::<u32, Args2>(target, args, args_4);
        BaselineAssembler::move_i32(masm, target, arg as i32);
        ArgumentSettingHelperIsRegister_2::<CallTrampolineBaselineDescriptor, 2, u32, Args2>::set_u32::<
            ArgumentSettingHelper_2<CallTrampolineBaselineDescriptor, 3, Args2>,
            { CallTrampolineBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 },
            T,
        >(masm, args, args_4);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args1: Copy>
    ArgumentSettingHelperIsRegister<Descriptor, ARG_INDEX, u32, Args1, Register, Register>
{
    #[inline]
    pub unsafe fn set_u32<const N: i32, const M: i32>(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: Args1,
        args_4: Register,
        args_5: Register,
    ) where
        PushHelper<Args1>: Push<Args1>,
        *mut MacroAssembler: PushSingle<Args1>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_register_3::<Args1, Register, Register>(target, args, args_4, args_5);
        BaselineAssembler::move_i32(masm, target, arg as i32);
        ArgumentSettingHelperRegister::<Descriptor, N, Args1>::set::<M>(masm, args, args_4, args_5);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args1: Copy, Args2: Copy>
    ArgumentSettingHelperIsRegister_3<Descriptor, ARG_INDEX, u32, Args1, Args2>
{
    #[inline]
    pub unsafe fn set_baseline_assembler_u32<const N: i32, const M: i32, T: Copy>(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: Args1,
        args_4: Args2,
    ) where
        PushHelper<Args1>: Push<Args1>,
        T: Push<Args2> + PushReverse<Args2>,
        *mut MacroAssembler: PushSingle<Args1>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber::<Args1, Args2>(target, args, args_4);
        BaselineAssembler::move_i32(masm, target, arg as i32);
        ArgumentSettingHelperNoIsRegister::<Descriptor, N, Args1, Args2>::set::<M, T>(masm, args, args_4);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args1: Copy>
    ArgumentSettingHelperIsRegister_2<Descriptor, ARG_INDEX, u32, Args1>
{
    #[inline]
    pub unsafe fn set_u32<T: Copy, const N: i32, U: Copy>(masm: *mut BaselineAssembler, arg: u32, args: Args1)
    where
        T: Set_2<Args1, N, U>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_2::<Args1>(target, args);
        BaselineAssembler::move_i32(masm, target, arg as i32);
        <T as Set_2<Args1, N, U>>::set(masm, args);
    }
}

impl<Args2: Copy, Args3: Copy>
    ArgumentSettingHelperIsRegister<CallTrampolineBaselineCompactDescriptor, 0, Register, u32, Args2, Args3>
{
    #[inline]
    pub unsafe fn set_register_u32<T: Copy>(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: Args2,
        args_5: Args3,
    ) where
        PushHelper<Args2>: Push<Args2>,
        T: Push<Args3> + PushReverse<Args3>,
        *mut MacroAssembler: PushSingle<Args2>,
    {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampolineBaselineCompactDescriptor>::get_register_parameter(0);
        check_setting_doesnt_clobber_register_3::<u32, Args2, Args3>(target, args, args_4, args_5);
        BaselineAssembler::move_(masm, target, arg);
        ArgumentSettingHelperIsRegister_3::<CallTrampolineBaselineCompactDescriptor, 1, u32, Args2, Args3>::set_baseline_assembler_u32::<2, { CallTrampolineBaselineCompactDescriptor::STACK_ARGUMENT_ORDER as i32 }, T>(masm, args, args_4, args_5);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy, Args2: Copy>
    ArgumentSettingHelperIsRegister_3<Descriptor, ARG_INDEX, Args0, u32, Args2>
{
    #[inline]
    pub unsafe fn set<const N: i32, T: Copy, const M: i32, U: Copy>(
        masm: *mut BaselineAssembler,
        arg: Args0,
        args: u32,
        args_4: Args2,
    ) where
        BaselineAssembler: Move<Args0>,
        T: Set_2<Args2, M, U>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber::<u32, Args2>(target, args, args_4);
        <BaselineAssembler as Move<Args0>>::move_(masm, target, arg);
        ArgumentSettingHelperIsRegister_2::<Descriptor, N, u32, Args2>::set_u32::<T, M, U>(masm, args, args_4);
    }
}

impl ArgumentSettingHelperCallWithSpreadBaselineDescriptor1 {
    #[inline]
    pub unsafe fn set_1(masm: *mut BaselineAssembler, arg: u32, args: Register, args_4: u32, args_5: RegisterList) {
        let target = StaticCallInterfaceDescriptor::<CallWithSpreadBaselineDescriptor>::get_register_parameter(1);
        check_setting_doesnt_clobber_register_3::<Register, u32, RegisterList>(target, args, args_4, args_5);
        BaselineAssembler::move_i32(masm, target, arg as i32);
        ArgumentSettingHelperCallWithSpreadBaselineDescriptor2::set::<
            3,
            ArgumentSettingHelperCallWithSpreadBaselineDescriptor4,
            { CallWithSpreadBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 },
            PushHelperRegisterList,
        >(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelperConstructWithSpreadBaselineDescriptor0 {
    #[inline]
    pub unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: register_x64::Register,
        args_4: u32,
        args_5: Register,
        args_6: TaggedTaggedIndex,
        args_7: RootIndex,
        args_8: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<ConstructWithSpreadBaselineDescriptor>::get_register_parameter(0);
        check_setting_doesnt_clobber_tagged_index(target, args, args_4, args_5, args_6, args_7, args_8);
        BaselineAssembler::move_(masm, target, arg);
        ArgumentSettingHelperConstructWithSpreadBaselineDescriptor1::set::<2, 3>(
            masm, args, args_4, args_5, args_6, args_7, args_8,
        );
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy>
    ArgumentSettingHelperIsRegister<Descriptor, ARG_INDEX, Args0, Args1, Args2, Args3>
{
    #[inline]
    pub unsafe fn set<const N: i32, T: Copy, U: Copy, const M: i32, V: Copy>(
        masm: *mut BaselineAssembler,
        arg: Args0,
        args: Args1,
        args_4: Args2,
        args_5: Args3,
    ) where
        BaselineAssembler: Move<Args0> + Move<Args1>,
        T: Set_5<Args2, Args3, U, M, V>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_register_3::<Args1, Args2, Args3>(target, args, args_4, args_5);
        <BaselineAssembler as Move<Args0>>::move_(masm, target, arg);
        ArgumentSettingHelperIsRegister_3::<Descriptor, N, Args1, Args2, Args3>::set_baseline_assembler::<T, U, M, V>(
            masm, args, args_4, args_5,
        );
    }
}

impl ArgumentSettingHelperConstructBaselineDescriptor0 {
    #[inline]
    pub unsafe fn set_construct_baseline_descriptor(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: register_x64::Register,
        args_4: u32,
        args_5: u32,
        args_6: RootIndex,
        args_7: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<ConstructBaselineDescriptor>::get_register_parameter_i32_5(0);
        check_setting_doesnt_clobber_3::<register_x64::Register, u32, u32, RootIndex, RegisterList>(
            target, args, args_4, args_5, args_6, args_7,
        );
        BaselineAssembler::move_(masm, target, arg);
        ArgumentSettingHelperConstructBaselineDescriptor1::set_u32_2(masm, args, args_4, args_5, args_6, args_7);
    }
}

impl ArgumentSettingHelperConstructBaselineDescriptor1 {
    #[inline]
    pub unsafe fn set_u32_2(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: u32,
        args_4: u32,
        args_5: RootIndex,
        args_6: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<ConstructBaselineDescriptor>::get_register_parameter_i32_5(1);
        check_setting_doesnt_clobber_register_2::<u32, u32, RootIndex, RegisterList>(
            target, args, args_4, args_5, args_6,
        );
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelperConstructBaselineDescriptor2::set_2(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelperConstructBaselineDescriptor2 {
    #[inline]
    pub unsafe fn set_2(masm: *mut BaselineAssembler, arg: u32, args: u32, args_4: RootIndex, args_5: RegisterList) {
        let target = StaticCallInterfaceDescriptor::<ConstructBaselineDescriptor>::get_register_parameter_i32_5(2);
        check_setting_doesnt_clobber_register_3::<u32, RootIndex, RegisterList>(target, args, args_4, args_5);
        BaselineAssembler::move_i32(masm, target, arg as i32);
        ArgumentSettingHelperConstructBaselineDescriptor3::set_construct_baseline_descriptor(
            masm, args, args_4, args_5,
        );
    }
}

impl ArgumentSettingHelperConstructBaselineDescriptor3 {
    #[inline]
    pub unsafe fn set_construct_baseline_descriptor(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: RootIndex,
        args_4: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<ConstructBaselineDescriptor>::get_register_parameter_i32_5(3);
        check_setting_doesnt_clobber::<RootIndex, RegisterList>(target, args, args_4);
        BaselineAssembler::move_i32(masm, target, arg as i32);
        ArgumentSettingHelperConstructBaselineDescriptor4::set::<
            { ConstructBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 },
            PushHelperRegisterList,
        >(masm, args, args_4);
    }
}

impl<Descriptor: Copy>
    ArgumentSettingHelperIsRegister<
        Descriptor,
        0,
        Operand,
        TaggedTaggedIndex,
        Handle<ObjectBoilerplateDescription>,
        TaggedSmi,
    >
{
    #[inline]
    pub unsafe fn set_operand(
        masm: *mut BaselineAssembler,
        arg: Operand,
        args: TaggedTaggedIndex,
        args_4: Handle<ObjectBoilerplateDescription>,
        args_5: TaggedSmi,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(0);
        check_setting_doesnt_clobber_register_3::<TaggedTaggedIndex, Handle<ObjectBoilerplateDescription>, TaggedSmi>(
            target, args, args_4, args_5,
        );
        BaselineAssembler::move_operand(masm, target, arg);
        ArgumentSettingHelperIsRegister_3::<
            Descriptor,
            1,
            TaggedTaggedIndex,
            Handle<ObjectBoilerplateDescription>,
            TaggedSmi,
        >::set_baseline_assembler_tagged_index(masm, args, args_4, args_5);
    }
}

impl<Descriptor: Copy>
    ArgumentSettingHelperIsRegister_3<Descriptor, 1, TaggedTaggedIndex, Handle<ObjectBoilerplateDescription>, TaggedSmi>
{
    #[inline]
    pub unsafe fn set_baseline_assembler_tagged_index(
        masm: *mut BaselineAssembler,
        arg: TaggedTaggedIndex,
        args: Handle<ObjectBoilerplateDescription>,
        args_4: TaggedSmi,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(1);
        check_setting_doesnt_clobber::<Handle<ObjectBoilerplateDescription>, TaggedSmi>(target, args, args_4);
        BaselineAssembler::move_tagged_index(masm, target, arg);
        ArgumentSettingHelperIsRegister_2::<Descriptor, 2, Handle<ObjectBoilerplateDescription>, TaggedSmi>::set_handle::<
            3,
        >(masm, args, args_4);
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, T: Copy, Args1: Copy>
    ArgumentSettingHelperIsRegister_2<Descriptor, ARG_INDEX, Handle<T>, Args1>
{
    #[inline]
    pub unsafe fn set_handle<const N: i32>(masm: *mut BaselineAssembler, arg: Handle<T>, args: Args1)
    where
        BaselineAssembler: Move<Args1>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(ARG_INDEX);
        check_setting_doesnt_clobber_2::<Args1>(target, args);
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<T>(arg));
        ArgumentSettingHelper::<Descriptor, N, Args1>::set(masm, args);
    }
}

impl<Descriptor: Copy, Args1: Copy, Args2: Copy, Args3: Copy>
    ArgumentSettingHelperIsRegister_4<Descriptor, 0, Register, Args1, Args2, Args3, TaggedTaggedIndex>
{
    #[inline]
    pub unsafe fn set_tagged_index(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Args1,
        args_4: Args2,
        args_5: Args3,
        args_6: TaggedTaggedIndex,
    ) where
        Descriptor: Registers<5>,
        BaselineAssembler: Move<Args1> + Move<Args2> + Move<Args3>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter_i32_6(0);
        check_setting_doesnt_clobber_register_2::<Args1, Args2, Args3, TaggedTaggedIndex>(
            target, args, args_4, args_5, args_6,
        );
        BaselineAssembler::move_(masm, target, arg);
        ArgumentSettingHelperIsRegister::<Descriptor, 1, Args1, Args2, Args3, TaggedTaggedIndex>::set_register_register(
            masm, args, args_4, args_5, args_6,
        );
    }
}

impl<Descriptor: Copy, Args0: Copy, Args1: Copy, Args2: Copy>
    ArgumentSettingHelperIsRegister<Descriptor, 1, Args0, Args1, Args2, TaggedTaggedIndex>
{
    #[inline]
    pub unsafe fn set_register_register(
        masm: *mut BaselineAssembler,
        arg: Args0,
        args: Args1,
        args_4: Args2,
        args_5: TaggedTaggedIndex,
    ) where
        Descriptor: Registers<5>,
        BaselineAssembler: Move<Args0> + Move<Args1> + Move<Args2>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter_i32_6(1);
        check_setting_doesnt_clobber_register_3::<Args1, Args2, TaggedTaggedIndex>(target, args, args_4, args_5);
        <BaselineAssembler as Move<Args0>>::move_(masm, target, arg);
        ArgumentSettingHelperIsRegister_3::<Descriptor, 2, Args1, Args2, TaggedTaggedIndex>::set_baseline_assembler_register_tagged_index(masm, args, args_4, args_5);
    }
}

impl<Descriptor: Copy, Args0: Copy, Args1: Copy>
    ArgumentSettingHelperIsRegister_3<Descriptor, 2, Args0, Args1, TaggedTaggedIndex>
{
    #[inline]
    pub unsafe fn set_baseline_assembler_register_tagged_index(
        masm: *mut BaselineAssembler,
        arg: Args0,
        args: Args1,
        args_4: TaggedTaggedIndex,
    ) where
        Descriptor: Registers<5>,
        BaselineAssembler: Move<Args0> + Move<Args1>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter_i32_6(2);
        check_setting_doesnt_clobber::<Args1, TaggedTaggedIndex>(target, args, args_4);
        <BaselineAssembler as Move<Args0>>::move_(masm, target, arg);
        ArgumentSettingHelperIsRegister_2::<Descriptor, 3, Args1, TaggedTaggedIndex>::set_5::<4>(masm, args, args_4);
    }
}

impl<Descriptor: Copy> ArgumentSettingHelperIsRegister_2<Descriptor, 0, Handle<ScopeInfo>, u32> {
    #[inline]
    pub unsafe fn set_scope_info(masm: *mut BaselineAssembler, arg: Handle<ScopeInfo>, args: u32) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(0);
        check_setting_doesnt_clobber_2::<u32>(target, args);
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<ScopeInfo>(arg));
        ArgumentSettingHelper::<Descriptor, 1, u32>::set_u32_2(masm, args);
    }
}

impl<Descriptor: Copy> ArgumentSettingHelper<Descriptor, 1, u32> {
    #[inline]
    pub unsafe fn set_u32_2(masm: *mut BaselineAssembler, arg: u32) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(1);
        check_setting_doesnt_clobber_register(target);
        BaselineAssembler::move_i32(masm, target, arg as i32);
    }
}

impl ArgumentSettingHelperForInNextDescriptor0 {
    #[inline]
    pub unsafe fn set_for_in_next_descriptor(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: Register,
        args_4: Register,
        args_5: Register,
        args_6: Register,
        args_7: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor::<ForInNextDescriptor>::get_register_parameter(0);
        check_setting_doesnt_clobber_3::<Register, Register, Register, Register, Operand>(
            target, args, args_4, args_5, args_6, args_7,
        );
        BaselineAssembler::move_i32(masm, target, arg as i32);
        ArgumentSettingHelperForInNextDescriptor1::set::<2, ()>(masm, args, args_4, args_5, args_6, args_7);
    }
}

impl ArgumentSettingHelperGetTemplateObjectDescriptor0 {
    #[inline]
    pub unsafe fn set_0(
        masm: *mut BaselineAssembler,
        arg: Handle<SharedFunctionInfo>,
        args: Handle<HeapObject>,
        args_4: u32,
        args_5: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor::<GetTemplateObjectDescriptor>::get_register_parameter(0);
        check_setting_doesnt_clobber_register_3::<Handle<HeapObject>, u32, Operand>(target, args, args_4, args_5);
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<SharedFunctionInfo>(arg));
        ArgumentSettingHelperGetTemplateObjectDescriptor1::set::<
            2,
            ArgumentSettingHelperGetTemplateObjectDescriptor3,
            0,
            (),
        >(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelperLoadBaselineDescriptor0 {
    #[inline]
    pub unsafe fn set_load_baseline_descriptor(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Handle<Name>,
        args_4: TaggedTaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<LoadBaselineDescriptor>::get_register_parameter_i32_3(0);
        check_setting_doesnt_clobber::<Handle<Name>, TaggedTaggedIndex>(target, args, args_4);
        BaselineAssembler::move_(masm, target, arg);
        ArgumentSettingHelperLoadBaselineDescriptor1::set_1(masm, args, args_4);
    }
}

impl ArgumentSettingHelperLoadBaselineDescriptor1 {
    #[inline]
    pub unsafe fn set_1(masm: *mut BaselineAssembler, arg: Handle<Name>, args: TaggedTaggedIndex) {
        let target = StaticCallInterfaceDescriptor::<LoadBaselineDescriptor>::get_register_parameter_i32_3(1);
        check_setting_doesnt_clobber_2::<TaggedTaggedIndex>(target, args);
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<Name>(arg));
        ArgumentSettingHelperLoadBaselineDescriptor2::set_3(masm, args);
    }
}

impl ArgumentSettingHelperLoadGlobalBaselineDescriptor0 {
    #[inline]
    pub unsafe fn set_0(masm: *mut BaselineAssembler, arg: Handle<Name>, args: TaggedTaggedIndex) {
        let target = StaticCallInterfaceDescriptor::<LoadGlobalBaselineDescriptor>::get_register_parameter_i32_2(0);
        check_setting_doesnt_clobber_2::<TaggedTaggedIndex>(target, args);
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<Name>(arg));
        ArgumentSettingHelperLoadGlobalBaselineDescriptor1::set_2(masm, args);
    }
}

impl<Descriptor: Copy, Args1: Copy, Args2: Copy>
    ArgumentSettingHelperIsRegister<Descriptor, 0, Register, Args1, Args2, TaggedTaggedIndex>
{
    #[inline]
    pub unsafe fn set_register(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Args1,
        args_4: Args2,
        args_5: TaggedTaggedIndex,
    ) where
        Descriptor: Registers<4>,
        ArgumentSettingHelperIsRegister_3<Descriptor, 1, Args1, Args2, TaggedTaggedIndex>: Set_4<Args1, Args2>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter_i32_4(0);
        check_setting_doesnt_clobber_register_3::<Args1, Args2, TaggedTaggedIndex>(target, args, args_4, args_5);
        BaselineAssembler::move_(masm, target, arg);
        <ArgumentSettingHelperIsRegister_3<Descriptor, 1, Args1, Args2, TaggedTaggedIndex> as Set_4<Args1, Args2>>::set(
            masm, args, args_4, args_5,
        );
    }
}

impl ArgumentSettingHelperLoadWithReceiverBaselineDescriptor1 {
    #[inline]
    pub unsafe fn set_load_with_receiver_baseline_descriptor(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: Handle<Name>,
        args_4: TaggedTaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<LoadWithReceiverBaselineDescriptor>::get_register_parameter_i32_4(1);
        check_setting_doesnt_clobber::<Handle<Name>, TaggedTaggedIndex>(target, args, args_4);
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelperLoadWithReceiverBaselineDescriptor2::set_2(masm, args, args_4);
    }
}

impl ArgumentSettingHelperLoadWithReceiverBaselineDescriptor2 {
    #[inline]
    pub unsafe fn set_2(masm: *mut BaselineAssembler, arg: Handle<Name>, args: TaggedTaggedIndex) {
        let target =
            StaticCallInterfaceDescriptor::<LoadWithReceiverBaselineDescriptor>::get_register_parameter_i32_4(2);
        check_setting_doesnt_clobber_2::<TaggedTaggedIndex>(target, args);
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<Name>(arg));
        ArgumentSettingHelperLoadWithReceiverBaselineDescriptor3::set_tagged_index(masm, args);
    }
}

impl<Descriptor: Copy> ArgumentSettingHelper<Descriptor, 3, TaggedTaggedIndex> {
    #[inline]
    pub unsafe fn set_tagged_index(masm: *mut BaselineAssembler, arg: TaggedTaggedIndex)
    where
        Descriptor: Registers<4>,
    {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter_i32_4(3);
        check_setting_doesnt_clobber_register(target);
        BaselineAssembler::move_tagged_index(masm, target, arg);
    }
}

impl ArgumentSettingHelperLookupBaselineDescriptor0 {
    #[inline]
    pub unsafe fn set_lookup_baseline_descriptor(
        masm: *mut BaselineAssembler,
        arg: Handle<Name>,
        args: TaggedTaggedIndex,
        args_4: TaggedTaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<LookupBaselineDescriptor>::get_register_parameter(0);
        check_setting_doesnt_clobber::<TaggedTaggedIndex, TaggedTaggedIndex>(target, args, args_4);
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<Name>(arg));
        ArgumentSettingHelperLookupBaselineDescriptor1::set::<ArgumentSettingHelperLookupBaselineDescriptor2, 0, ()>(
            masm, args, args_4,
        );
    }
}

impl ArgumentSettingHelperStoreBaselineDescriptor1Name {
    #[inline]
    pub unsafe fn set_store_baseline_descriptor(
        masm: *mut BaselineAssembler,
        arg: Handle<Name>,
        args: register_x64::Register,
        args_4: TaggedTaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<StoreBaselineDescriptor>::get_register_parameter_i32_4(1);
        check_setting_doesnt_clobber::<register_x64::Register, TaggedTaggedIndex>(target, args, args_4);
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<Name>(arg));
        ArgumentSettingHelperStoreBaselineDescriptor2::set_2(masm, args, args_4);
    }
}

impl<Args0: Copy>
    ArgumentSettingHelperIsRegister_3<StoreBaselineDescriptor, 1, Args0, register_x64::Register, TaggedTaggedIndex>
{
    #[inline]
    pub unsafe fn set_baseline_assembler_register_tagged_index_2(
        masm: *mut BaselineAssembler,
        arg: Args0,
        args: register_x64::Register,
        args_4: TaggedTaggedIndex,
    ) where
        BaselineAssembler: Move<Args0>,
    {
        let target = StaticCallInterfaceDescriptor::<StoreBaselineDescriptor>::get_register_parameter_i32_4(1);
        check_setting_doesnt_clobber::<register_x64::Register, TaggedTaggedIndex>(target, args, args_4);
        <BaselineAssembler as Move<Args0>>::move_(masm, target, arg);
        ArgumentSettingHelperStoreBaselineDescriptor2::set_2(masm, args, args_4);
    }
}

impl ArgumentSettingHelperStoreBaselineDescriptor2 {
    #[inline]
    pub unsafe fn set_2(masm: *mut BaselineAssembler, arg: register_x64::Register, args: TaggedTaggedIndex) {
        let target = StaticCallInterfaceDescriptor::<StoreBaselineDescriptor>::get_register_parameter_i32_4(2);
        check_setting_doesnt_clobber_2::<TaggedTaggedIndex>(target, args);
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelperStoreBaselineDescriptor3::set_tagged_index(masm, args);
    }
}

impl ArgumentSettingHelperStoreGlobalBaselineDescriptor0 {
    #[inline]
    pub unsafe fn set_store_global_baseline_descriptor(
        masm: *mut BaselineAssembler,
        arg: Handle<Name>,
        args: register_x64::Register,
        args_4: TaggedTaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<StoreGlobalBaselineDescriptor>::get_register_parameter_i32_3(0);
        check_setting_doesnt_clobber::<register_x64::Register, TaggedTaggedIndex>(target, args, args_4);
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<Name>(arg));
        ArgumentSettingHelperStoreGlobalBaselineDescriptor1::set_3(masm, args, args_4);
    }
}

impl<Descriptor: Copy> ArgumentSettingHelperIsRegister_2<Descriptor, 0, register_x64::Register, u32> {
    #[inline]
    pub unsafe fn set_register_2(masm: *mut BaselineAssembler, arg: register_x64::Register, args: u32) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::get_register_parameter(0);
        check_setting_doesnt_clobber_2::<u32>(target, args);
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelper::<Descriptor, 1, u32>::set_u32_2(masm, args);
    }
}

pub trait Set_5<Args0, Args1, T, const N: i32, U>: Sized {
    unsafe fn set(masm: *mut BaselineAssembler, arg: Args0, args: Args1);
}

pub trait Set_2<Args0, const N: i32, T>: Sized {
    unsafe fn set(masm: *mut BaselineAssembler, arg: Args0);
}

pub trait Set_3<Args0, Args1, Args2, Args3, Args4, Args5, const N: i32, const M: i32>: Sized {
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Args0,
        args: Args1,
        args_4: Args2,
        args_5: Args3,
        args_6: Args4,
        args_7: Args5,
    );
}

pub trait Set<Args0, Args1, Args2, Args3, T>: Sized {
    unsafe fn set(masm: *mut BaselineAssembler, arg: Args0, args: Args1, args_4: Args2, args_5: Args3);
}

pub trait Set_4<Args0, Args1>: Sized {
    unsafe fn set(masm: *mut BaselineAssembler, arg: Args0, args: Args1, args_4: TaggedTaggedIndex);
}

impl<Args0: Copy, Args1: Copy, Descriptor: Copy, const ARG_INDEX: i32, T: Copy, const N: i32, U: Copy>
    Set_5<Args0, Args1, T, N, U> for ArgumentSettingHelperIsRegister_2<Descriptor, ARG_INDEX, Args0, Args1>
where
    BaselineAssembler: Move<Args0>,
    T: Set_2<Args1, N, U>,
{
    #[inline(always)]
    unsafe fn set(masm: *mut BaselineAssembler, arg: Args0, args: Args1) {
        ArgumentSettingHelperIsRegister_2::<Descriptor, ARG_INDEX, Args0, Args1>::set::<T, N, U>(masm, arg, args)
    }
}

impl<Args0: Copy, Descriptor: Copy, const ARG_INDEX: i32> Set_2<Args0, 0, ()>
    for ArgumentSettingHelper<Descriptor, ARG_INDEX, Args0>
where
    BaselineAssembler: Move<Args0>,
{
    #[inline(always)]
    unsafe fn set(masm: *mut BaselineAssembler, arg: Args0) {
        ArgumentSettingHelper::<Descriptor, ARG_INDEX, Args0>::set(masm, arg)
    }
}

impl
    Set_3<
        register_x64::Register,
        register_x64::Register,
        register_x64::Register,
        i32,
        register_x64::Register,
        Handle<BytecodeArray>,
        0,
        0,
    > for ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor0
{
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: register_x64::Register,
        args_4: register_x64::Register,
        args_5: i32,
        args_6: register_x64::Register,
        args_7: Handle<BytecodeArray>,
    ) {
        ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor0::set_baseline_out_of_line_prologue_descriptor(
            masm, arg, args, args_4, args_5, args_6, args_7,
        )
    }
}

impl Set<register_x64::Register, u32, RootIndex, RegisterList, ()> for ArgumentSettingHelperCallTrampolineDescriptor0 {
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: u32,
        args_4: RootIndex,
        args_5: RegisterList,
    ) {
        ArgumentSettingHelperCallTrampolineDescriptor0::set_0(masm, arg, args, args_4, args_5)
    }
}

impl<
    Args0: Copy,
    Args2: Copy,
    Args3: Copy,
    Args4: Copy,
    Args5: Copy,
    Descriptor: Copy,
    const ARG_INDEX: i32,
    const N: i32,
    const M: i32,
> Set_3<Args0, u32, Args2, Args3, Args4, Args5, N, M>
    for ArgumentSettingHelperIsRegister_5<Descriptor, ARG_INDEX, Args0, u32, Args2, Args3, Args4, Args5>
where
    BaselineAssembler: Move<Args0>,
    ArgumentSettingHelperIsRegister<Descriptor, M, Args2, Args3, Args4, Args5>: Set<Args2, Args3, Args4, Args5, ()>,
{
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Args0,
        args: u32,
        args_4: Args2,
        args_5: Args3,
        args_6: Args4,
        args_7: Args5,
    ) {
        ArgumentSettingHelperIsRegister_5::<Descriptor, ARG_INDEX, Args0, u32, Args2, Args3, Args4, Args5>::set::<N, M>(
            masm, arg, args, args_4, args_5, args_6, args_7,
        )
    }
}

impl<Args3: Copy, T: Copy> Set<Register, u32, u32, Args3, T>
    for ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 0, Register, u32, u32, Args3>
where
    T: Push<Args3> + PushReverse<Args3>,
{
    #[inline(always)]
    unsafe fn set(masm: *mut BaselineAssembler, arg: Register, args: u32, args_4: u32, args_5: Args3) {
        ArgumentSettingHelperIsRegister::<CallTrampolineBaselineDescriptor, 0, Register, u32, u32, Args3>::set_register_u32_u32::<T>(masm, arg, args, args_4, args_5)
    }
}

impl<Args2: Copy, Args3: Copy, T: Copy> Set<u32, u32, Args2, Args3, T>
    for ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 1, u32, u32, Args2, Args3>
where
    PushHelper<Args2>: Push<Args2>,
    T: Push<Args3> + PushReverse<Args3>,
    *mut MacroAssembler: PushSingle<Args2>,
{
    #[inline(always)]
    unsafe fn set(masm: *mut BaselineAssembler, arg: u32, args: u32, args_4: Args2, args_5: Args3) {
        ArgumentSettingHelperIsRegister::<CallTrampolineBaselineDescriptor, 1, u32, u32, Args2, Args3>::set_u32_u32::<T>(
            masm, arg, args, args_4, args_5,
        )
    }
}

impl<T: Copy> Set<u32, T, Register, Register, ()>
    for ArgumentSettingHelperIsRegister<CallTrampolineBaselineDescriptor, 2, u32, T, Register, Register>
where
    PushHelper<T>: Push<T>,
    *mut MacroAssembler: PushSingle<T>,
{
    #[inline(always)]
    unsafe fn set(masm: *mut BaselineAssembler, arg: u32, args: T, args_4: Register, args_5: Register) {
        ArgumentSettingHelperIsRegister::<CallTrampolineBaselineDescriptor, 2, u32, T, Register, Register>::set_u32::<
            3,
            { CallTrampolineBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 },
        >(masm, arg, args, args_4, args_5)
    }
}

impl<T: Copy> Set<u32, T, Register, Register, ()>
    for ArgumentSettingHelperIsRegister<CallTrampolineBaselineCompactDescriptor, 1, u32, T, Register, Register>
where
    PushHelper<T>: Push<T>,
    *mut MacroAssembler: PushSingle<T>,
{
    #[inline(always)]
    unsafe fn set(masm: *mut BaselineAssembler, arg: u32, args: T, args_4: Register, args_5: Register) {
        ArgumentSettingHelperIsRegister::<CallTrampolineBaselineCompactDescriptor, 1, u32, T, Register, Register>::set_u32::<2, { CallTrampolineBaselineCompactDescriptor::STACK_ARGUMENT_ORDER as i32 }>(masm, arg, args, args_4, args_5)
    }
}

impl<Args2: Copy, Args3: Copy, T: Copy> Set<Register, u32, Args2, Args3, T>
    for ArgumentSettingHelperIsRegister<CallTrampolineBaselineCompactDescriptor, 0, Register, u32, Args2, Args3>
where
    PushHelper<Args2>: Push<Args2>,
    T: Push<Args3> + PushReverse<Args3>,
    *mut MacroAssembler: PushSingle<Args2>,
{
    #[inline(always)]
    unsafe fn set(masm: *mut BaselineAssembler, arg: Register, args: u32, args_4: Args2, args_5: Args3) {
        ArgumentSettingHelperIsRegister::<CallTrampolineBaselineCompactDescriptor, 0, Register, u32, Args2, Args3>::set_register_u32::<T>(masm, arg, args, args_4, args_5)
    }
}

impl Set<u32, Register, u32, RegisterList, ()> for ArgumentSettingHelperCallWithSpreadBaselineDescriptor1 {
    #[inline(always)]
    unsafe fn set(masm: *mut BaselineAssembler, arg: u32, args: Register, args_4: u32, args_5: RegisterList) {
        ArgumentSettingHelperCallWithSpreadBaselineDescriptor1::set_1(masm, arg, args, args_4, args_5)
    }
}

impl Set<Register, TaggedTaggedIndex, RootIndex, RegisterList, ()>
    for ArgumentSettingHelperConstructWithSpreadBaselineDescriptor3
{
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: TaggedTaggedIndex,
        args_4: RootIndex,
        args_5: RegisterList,
    ) {
        ArgumentSettingHelperConstructWithSpreadBaselineDescriptor3::set::<
            4,
            ArgumentSettingHelperConstructWithSpreadBaselineDescriptor5,
            PushHelperRegisterList,
            { ConstructWithSpreadBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 },
            (),
        >(masm, arg, args, args_4, args_5)
    }
}

impl Set<Operand, TaggedTaggedIndex, Handle<HeapObject>, TaggedSmi, ()>
    for ArgumentSettingHelperCreateArrayFromSlowBoilerplateDescriptor0
{
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Operand,
        args: TaggedTaggedIndex,
        args_4: Handle<HeapObject>,
        args_5: TaggedSmi,
    ) {
        ArgumentSettingHelperCreateArrayFromSlowBoilerplateDescriptor0::set::<
            1,
            ArgumentSettingHelperCreateArrayFromSlowBoilerplateDescriptor2,
            ArgumentSettingHelperCreateArrayFromSlowBoilerplateDescriptor3,
            0,
            (),
        >(masm, arg, args, args_4, args_5)
    }
}

impl Set<Operand, TaggedTaggedIndex, Handle<HeapObject>, TaggedSmi, ()>
    for ArgumentSettingHelperCreateRegExpLiteralDescriptor0
{
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Operand,
        args: TaggedTaggedIndex,
        args_4: Handle<HeapObject>,
        args_5: TaggedSmi,
    ) {
        ArgumentSettingHelperCreateRegExpLiteralDescriptor0::set::<
            1,
            ArgumentSettingHelperCreateRegExpLiteralDescriptor2,
            ArgumentSettingHelperCreateRegExpLiteralDescriptor3,
            0,
            (),
        >(masm, arg, args, args_4, args_5)
    }
}

impl Set<Operand, TaggedTaggedIndex, Handle<HeapObject>, TaggedSmi, ()>
    for ArgumentSettingHelperCreateShallowArrayLiteralDescriptor0
{
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Operand,
        args: TaggedTaggedIndex,
        args_4: Handle<HeapObject>,
        args_5: TaggedSmi,
    ) {
        ArgumentSettingHelperCreateShallowArrayLiteralDescriptor0::set::<
            1,
            ArgumentSettingHelperCreateShallowArrayLiteralDescriptor2,
            ArgumentSettingHelperCreateShallowArrayLiteralDescriptor3,
            0,
            (),
        >(masm, arg, args, args_4, args_5)
    }
}

impl Set<Register, Register, Register, Operand, ()> for ArgumentSettingHelperForInNextDescriptor2 {
    #[inline(always)]
    unsafe fn set(masm: *mut BaselineAssembler, arg: Register, args: Register, args_4: Register, args_5: Operand) {
        ArgumentSettingHelperForInNextDescriptor2::set::<
            3,
            ArgumentSettingHelperForInNextDescriptor4,
            ArgumentSettingHelperForInNextDescriptor5,
            { STACK_ARGUMENT_ORDER as i32 },
            PushHelper<Operand>,
        >(masm, arg, args, args_4, args_5)
    }
}

impl Set<register_x64::Register, register_x64::Register, TaggedSmi, TaggedTaggedIndex, ()>
    for ArgumentSettingHelperStoreContextElementBaselineDescriptor0
{
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: register_x64::Register,
        args_4: TaggedSmi,
        args_5: TaggedTaggedIndex,
    ) {
        ArgumentSettingHelperStoreContextElementBaselineDescriptor0::set::<
            1,
            ArgumentSettingHelperStoreContextElementBaselineDescriptor2,
            ArgumentSettingHelperStoreContextElementBaselineDescriptor3,
            0,
            (),
        >(masm, arg, args, args_4, args_5)
    }
}

impl Set<register_x64::Register, i32, i32, i32, ()> for ArgumentSettingHelperSuspendGeneratorBaselineDescriptor0 {
    #[inline(always)]
    unsafe fn set(masm: *mut BaselineAssembler, arg: register_x64::Register, args: i32, args_4: i32, args_5: i32) {
        ArgumentSettingHelperSuspendGeneratorBaselineDescriptor0::set::<
            1,
            ArgumentSettingHelperSuspendGeneratorBaselineDescriptor2,
            ArgumentSettingHelperSuspendGeneratorBaselineDescriptor3,
            0,
            (),
        >(masm, arg, args, args_4, args_5)
    }
}

impl Set_3<Register, register_x64::Register, u32, u32, RootIndex, RegisterList, 0, 0>
    for ArgumentSettingHelperConstructBaselineDescriptor0
{
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: register_x64::Register,
        args_4: u32,
        args_5: u32,
        args_6: RootIndex,
        args_7: RegisterList,
    ) {
        ArgumentSettingHelperConstructBaselineDescriptor0::set_construct_baseline_descriptor(
            masm, arg, args, args_4, args_5, args_6, args_7,
        )
    }
}

impl Set<Operand, TaggedTaggedIndex, Handle<ObjectBoilerplateDescription>, TaggedSmi, ()>
    for ArgumentSettingHelperCreateObjectFromSlowBoilerplateDescriptor0
{
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Operand,
        args: TaggedTaggedIndex,
        args_4: Handle<ObjectBoilerplateDescription>,
        args_5: TaggedSmi,
    ) {
        ArgumentSettingHelperCreateObjectFromSlowBoilerplateDescriptor0::set_operand(masm, arg, args, args_4, args_5)
    }
}

impl Set<Operand, TaggedTaggedIndex, Handle<ObjectBoilerplateDescription>, TaggedSmi, ()>
    for ArgumentSettingHelperCreateShallowObjectLiteralDescriptor0
{
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Operand,
        args: TaggedTaggedIndex,
        args_4: Handle<ObjectBoilerplateDescription>,
        args_5: TaggedSmi,
    ) {
        ArgumentSettingHelperCreateShallowObjectLiteralDescriptor0::set_operand(masm, arg, args, args_4, args_5)
    }
}

impl Set_3<u32, Register, Register, Register, Register, Operand, 0, 0> for ArgumentSettingHelperForInNextDescriptor0 {
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: Register,
        args_4: Register,
        args_5: Register,
        args_6: Register,
        args_7: Operand,
    ) {
        ArgumentSettingHelperForInNextDescriptor0::set_for_in_next_descriptor(
            masm, arg, args, args_4, args_5, args_6, args_7,
        )
    }
}

impl Set<Handle<SharedFunctionInfo>, Handle<HeapObject>, u32, Operand, ()>
    for ArgumentSettingHelperGetTemplateObjectDescriptor0
{
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Handle<SharedFunctionInfo>,
        args: Handle<HeapObject>,
        args_4: u32,
        args_5: Operand,
    ) {
        ArgumentSettingHelperGetTemplateObjectDescriptor0::set_0(masm, arg, args, args_4, args_5)
    }
}

impl Set<Register, register_x64::Register, Handle<Name>, TaggedTaggedIndex, ()>
    for ArgumentSettingHelperLoadWithReceiverBaselineDescriptor0
{
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: register_x64::Register,
        args_4: Handle<Name>,
        args_5: TaggedTaggedIndex,
    ) {
        ArgumentSettingHelperLoadWithReceiverBaselineDescriptor0::set_register(masm, arg, args, args_4, args_5)
    }
}

impl<T: Copy> Set<Register, T, register_x64::Register, TaggedTaggedIndex, ()>
    for ArgumentSettingHelperIsRegister<
        StoreBaselineDescriptor,
        0,
        Register,
        T,
        register_x64::Register,
        TaggedTaggedIndex,
    >
where
    ArgumentSettingHelperIsRegister_3<StoreBaselineDescriptor, 1, T, register_x64::Register, TaggedTaggedIndex>:
        Set_4<T, register_x64::Register>,
{
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: T,
        args_4: register_x64::Register,
        args_5: TaggedTaggedIndex,
    ) {
        ArgumentSettingHelperIsRegister::<
            StoreBaselineDescriptor,
            0,
            Register,
            T,
            register_x64::Register,
            TaggedTaggedIndex,
        >::set_register(masm, arg, args, args_4, args_5)
    }
}

impl Set_4<register_x64::Register, Handle<Name>> for ArgumentSettingHelperLoadWithReceiverBaselineDescriptor1 {
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: Handle<Name>,
        args_4: TaggedTaggedIndex,
    ) {
        ArgumentSettingHelperLoadWithReceiverBaselineDescriptor1::set_load_with_receiver_baseline_descriptor(
            masm, arg, args, args_4,
        )
    }
}

impl Set_4<Handle<Name>, register_x64::Register> for ArgumentSettingHelperStoreBaselineDescriptor1Name {
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Handle<Name>,
        args: register_x64::Register,
        args_4: TaggedTaggedIndex,
    ) {
        ArgumentSettingHelperStoreBaselineDescriptor1Name::set_store_baseline_descriptor(masm, arg, args, args_4)
    }
}

impl Set_4<register_x64::Register, register_x64::Register> for ArgumentSettingHelperStoreBaselineDescriptor1Register {
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: register_x64::Register,
        args_4: TaggedTaggedIndex,
    ) {
        ArgumentSettingHelperStoreBaselineDescriptor1Register::set_baseline_assembler_register_tagged_index_2(
            masm, arg, args, args_4,
        )
    }
}

impl Set_4<Register, register_x64::Register> for ArgumentSettingHelperStoreBaselineDescriptor1Register_2 {
    #[inline(always)]
    unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: register_x64::Register,
        args_4: TaggedTaggedIndex,
    ) {
        ArgumentSettingHelperStoreBaselineDescriptor1Register_2::set_baseline_assembler_register_tagged_index_2(
            masm, arg, args, args_4,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper0<Descriptor> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Descriptor>,
}

impl<Descriptor: Copy> ArgumentSettingHelper0<Descriptor> {
    #[inline]
    pub unsafe fn set<const N: i32>(masm: *mut BaselineAssembler, list: RegisterList)
    where
        StaticCallInterfaceDescriptor<Descriptor>: GetParameterCount,
    {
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
            BaselineAssembler::move_operand(
                masm,
                target,
                BaselineAssembler::register_frame_operand(list.index(i as usize)),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl<Descriptor: Copy, const N: i32> Set_2<RegisterList, N, ()> for ArgumentSettingHelper0<Descriptor>
where
    StaticCallInterfaceDescriptor<Descriptor>: GetParameterCount,
{
    #[inline(always)]
    unsafe fn set(masm: *mut BaselineAssembler, list: RegisterList) {
        ArgumentSettingHelper0::<Descriptor>::set::<N>(masm, list)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelperNoIsRegister<Descriptor, const ARG_INDEX: i32, Args0, Args1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0, Args1)>,
}

pub type ArgumentSettingHelperCallTrampolineDescriptor2 =
    ArgumentSettingHelperNoIsRegister<CallTrampolineDescriptor, 2, RootIndex, RegisterList>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelperRegister<Descriptor, const ARG_INDEX: i32, Args0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0)>,
}

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterRootIndex =
    ArgumentSettingHelperRegister<CallTrampolineBaselineDescriptor, 3, RootIndex>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterRootIndex_2 =
    ArgumentSettingHelperNoIsRegister<CallTrampolineBaselineDescriptor, 3, RootIndex, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterList3 =
    ArgumentSettingHelperNoIsRegister<CallTrampolineBaselineDescriptor, 3, RootIndex, RegisterList>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_2<Descriptor, const ARG_INDEX: i32, Args0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0)>,
}

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRootIndex_2 =
    ArgumentSettingHelper_2<CallTrampolineBaselineDescriptor, 3, RootIndex>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterRegister =
    ArgumentSettingHelperRegister<CallTrampolineBaselineDescriptor, 3, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterRegister_2 =
    ArgumentSettingHelperNoIsRegister<CallTrampolineBaselineDescriptor, 3, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegister =
    ArgumentSettingHelper_2<CallTrampolineBaselineDescriptor, 3, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineDescriptorRegisterList =
    ArgumentSettingHelper_2<CallTrampolineBaselineDescriptor, 3, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRegisterRootIndex =
    ArgumentSettingHelperRegister<CallTrampolineBaselineCompactDescriptor, 2, RootIndex>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRegisterRootIndex_2 =
    ArgumentSettingHelperNoIsRegister<CallTrampolineBaselineCompactDescriptor, 2, RootIndex, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRegisterList2 =
    ArgumentSettingHelperNoIsRegister<CallTrampolineBaselineCompactDescriptor, 2, RootIndex, RegisterList>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRootIndex_2 =
    ArgumentSettingHelper_2<CallTrampolineBaselineCompactDescriptor, 2, RootIndex>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRegisterRegister =
    ArgumentSettingHelperRegister<CallTrampolineBaselineCompactDescriptor, 2, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRegisterRegister_2 =
    ArgumentSettingHelperNoIsRegister<CallTrampolineBaselineCompactDescriptor, 2, Register, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRegister =
    ArgumentSettingHelper_2<CallTrampolineBaselineCompactDescriptor, 2, Register>;

pub type ArgumentSettingHelperCallTrampolineBaselineCompactDescriptorRegisterList =
    ArgumentSettingHelper_2<CallTrampolineBaselineCompactDescriptor, 2, RegisterList>;

pub type ArgumentSettingHelperCallWithSpreadBaselineDescriptor4 =
    ArgumentSettingHelper_2<CallWithSpreadBaselineDescriptor, 4, RegisterList>;

pub type ArgumentSettingHelperConstructWithSpreadBaselineDescriptor5 =
    ArgumentSettingHelperNoIsRegister<ConstructWithSpreadBaselineDescriptor, 5, RootIndex, RegisterList>;

pub type ArgumentSettingHelperConstructBaselineDescriptor4 =
    ArgumentSettingHelperNoIsRegister<ConstructBaselineDescriptor, 4, RootIndex, RegisterList>;

pub type ArgumentSettingHelperForInNextDescriptor5 = ArgumentSettingHelper_2<ForInNextDescriptor, 5, Operand>;

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy, Args1: Copy>
    ArgumentSettingHelperNoIsRegister<Descriptor, ARG_INDEX, Args0, Args1>
{
    #[inline]
    pub unsafe fn set<const N: i32, T: Copy>(masm: *mut BaselineAssembler, arg: Args0, args: Args1)
    where
        PushHelper<Args0>: Push<Args0>,
        T: Push<Args1> + PushReverse<Args1>,
        *mut MacroAssembler: PushSingle<Args0>,
    {
        if matches!(StackArgumentOrder::stack_argument_order(N), StackArgumentOrder::Default) {
            BaselineAssembler::push_3::<Args0, Args1, T>(masm, arg, args);
        } else {
            BaselineAssembler::push_reverse_2::<Args0, Args1, T>(masm, arg, args);
        }
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy> ArgumentSettingHelperRegister<Descriptor, ARG_INDEX, Args0> {
    #[inline]
    pub unsafe fn set<const N: i32>(masm: *mut BaselineAssembler, arg: Args0, args: Register, args_4: Register)
    where
        PushHelper<Args0>: Push<Args0>,
        *mut MacroAssembler: PushSingle<Args0>,
    {
        if matches!(StackArgumentOrder::stack_argument_order(N), StackArgumentOrder::Default) {
            BaselineAssembler::push_register::<Args0>(masm, arg, args, args_4);
        } else {
            BaselineAssembler::push_reverse_register::<Args0>(masm, arg, args, args_4);
        }
    }
}

impl<Descriptor: Copy, const ARG_INDEX: i32, Args0: Copy> ArgumentSettingHelper_2<Descriptor, ARG_INDEX, Args0> {
    #[inline]
    pub unsafe fn set<const N: i32, T: Copy>(masm: *mut BaselineAssembler, arg: Args0)
    where
        T: Push<Args0> + PushReverse<Args0>,
    {
        if matches!(StackArgumentOrder::stack_argument_order(N), StackArgumentOrder::Default) {
            BaselineAssembler::push::<Args0, T>(masm, arg);
        } else {
            BaselineAssembler::push_reverse::<Args0, T>(masm, arg);
        }
    }
}

impl<Args0: Copy, Args1: Copy, Descriptor: Copy, const ARG_INDEX: i32, const N: i32, T: Copy>
    Set_5<Args0, Args1, T, N, ()> for ArgumentSettingHelperNoIsRegister<Descriptor, ARG_INDEX, Args0, Args1>
where
    PushHelper<Args0>: Push<Args0>,
    T: Push<Args1> + PushReverse<Args1>,
    *mut MacroAssembler: PushSingle<Args0>,
{
    #[inline(always)]
    unsafe fn set(masm: *mut BaselineAssembler, arg: Args0, args: Args1) {
        ArgumentSettingHelperNoIsRegister::<Descriptor, ARG_INDEX, Args0, Args1>::set::<N, T>(masm, arg, args)
    }
}

impl<Args0: Copy, Descriptor: Copy, const ARG_INDEX: i32, const N: i32, T: Copy> Set_2<Args0, N, T>
    for ArgumentSettingHelper_2<Descriptor, ARG_INDEX, Args0>
where
    T: Push<Args0> + PushReverse<Args0>,
{
    #[inline(always)]
    unsafe fn set(masm: *mut BaselineAssembler, arg: Args0) {
        ArgumentSettingHelper_2::<Descriptor, ARG_INDEX, Args0>::set::<N, T>(masm, arg)
    }
}

pub unsafe fn move_arguments_for_builtin_baseline_assembler_2<
    Args0: Copy,
    Args1: Copy,
    Args2: Copy,
    T: Copy,
    const N: bool,
>(
    masm: *mut BaselineAssembler,
    args: Args0,
    args_3: Args1,
    args_4: Args2,
) where
    T: Registers<3>,
    BaselineAssembler: Move<Args0> + Move<Args1> + Move<Args2>,
{
    check_args::<Args0, Args1, Args2>(masm, args, args_3, args_4);
    ArgumentSettingHelperIsRegister_3::<T, 0, Args0, Args1, Args2>::set_baseline_assembler_register(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<N>() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_baseline_assembler_register<T: Copy, const N: bool>(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: register_x64::Register,
    args_4: u32,
) where
    T: Registers<3>,
{
    check_args::<Register, register_x64::Register, u32>(masm, args, args_3, args_4);
    ArgumentSettingHelperIsRegister_3::<T, 0, Register, register_x64::Register, u32>::set_baseline_assembler_register_u32(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<N>() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_baseline_assembler_3<
    Args0: Copy,
    Args1: Copy,
    Args2: Copy,
    T: Copy,
    const N: bool,
>(
    masm: *mut BaselineAssembler,
    args: Args0,
    args_3: Args1,
    args_4: Args2,
) where
    BaselineAssembler: Move<Args0> + Move<Args1> + Move<Args2>,
{
    check_args::<Args0, Args1, Args2>(masm, args, args_3, args_4);
    ArgumentSettingHelperIsRegister_3::<T, 0, Args0, Args1, Args2>::set_baseline_assembler::<
        ArgumentSettingHelperIsRegister_2<T, 1, Args1, Args2>,
        ArgumentSettingHelper<T, 2, Args2>,
        0,
        (),
    >(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<N>() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_2<Args0: Copy, T: Copy, const N: i32, U: Copy, const M: bool>(
    masm: *mut BaselineAssembler,
    args: Args0,
) where
    T: Set_2<Args0, N, ()>,
{
    check_args_4::<Args0>(masm, args);
    <T as Set_2<Args0, N, ()>>::set(masm, args);
    if StaticCallInterfaceDescriptor::<U>::has_context_parameter::<M>() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_i32(masm: *mut BaselineAssembler, args: i32, args_3: i32) {
    check_args_baseline_assembler_2::<i32, i32>(masm, args, args_3);
    ArgumentSettingHelperBaselineLeaveFrameDescriptor0::set_0(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<BaselineLeaveFrameDescriptor>::has_context_parameter::<
        { BaselineLeaveFrameDescriptor::NO_CONTEXT },
    >() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_register_baseline_on_stack_replacement(
    masm: *mut BaselineAssembler,
    args: register_x64::Register,
    args_3: register_x64::Register,
) {
    check_args_baseline_assembler_2::<register_x64::Register, register_x64::Register>(masm, args, args_3);
    ArgumentSettingHelperOnStackReplacementDescriptor0::set_5::<1>(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<OnStackReplacementDescriptor>::has_context_parameter::<{ NO_CONTEXT }>() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_3<
    Args0: Copy,
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    Args4: Copy,
    Args5: Copy,
    T: Copy,
    const N: i32,
    const M: i32,
    const K: bool,
>(
    masm: *mut BaselineAssembler,
    args: Args0,
    args_3: Args1,
    args_4: Args2,
    args_5: Args3,
    args_6: Args4,
    args_7: Args5,
) where
    ArgumentSettingHelperIsRegister_5<T, 0, Args0, Args1, Args2, Args3, Args4, Args5>:
        Set_3<Args0, Args1, Args2, Args3, Args4, Args5, N, M>,
{
    check_args_3::<Args0, Args1, Args2, Args3, Args4, Args5>(masm, args, args_3, args_4, args_5, args_6, args_7);
    <ArgumentSettingHelperIsRegister_5<T, 0, Args0, Args1, Args2, Args3, Args4, Args5> as Set_3<
        Args0,
        Args1,
        Args2,
        Args3,
        Args4,
        Args5,
        N,
        M,
    >>::set(masm, args, args_3, args_4, args_5, args_6, args_7);
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<K>() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_4<Args0: Copy, Args1: Copy, T: Copy, const N: bool>(
    masm: *mut BaselineAssembler,
    args: Args0,
    args_3: Args1,
) where
    BaselineAssembler: Move<Args0> + Move<Args1>,
{
    check_args_baseline_assembler_2::<Args0, Args1>(masm, args, args_3);
    ArgumentSettingHelperIsRegister_2::<T, 0, Args0, Args1>::set::<ArgumentSettingHelper<T, 1, Args1>, 0, ()>(
        masm, args, args_3,
    );
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<N>() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_u32<Args2: Copy, Args3: Copy, Args4: Copy, T: Copy, U: Copy, const N: bool>(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: Args2,
    args_5: Args3,
    args_6: Args4,
) where
    ArgumentSettingHelperIsRegister<T, 1, u32, Args2, Args3, Args4>: Set<u32, Args2, Args3, Args4, U>,
{
    check_args_register::<u32, Args2, Args3, Args4>(masm, args, args_3, args_4, args_5, args_6);
    ArgumentSettingHelperIsRegister_4::<T, 0, Register, u32, Args2, Args3, Args4>::set::<1, U>(
        masm, args, args_3, args_4, args_5, args_6,
    );
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<N>() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin<
    Args0: Copy,
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    T: Copy,
    U: Copy,
    const N: bool,
>(
    masm: *mut BaselineAssembler,
    args: Args0,
    args_3: Args1,
    args_4: Args2,
    args_5: Args3,
) where
    ArgumentSettingHelperIsRegister<T, 0, Args0, Args1, Args2, Args3>: Set<Args0, Args1, Args2, Args3, U>,
{
    check_args_baseline_assembler::<Args0, Args1, Args2, Args3>(masm, args, args_3, args_4, args_5);
    <ArgumentSettingHelperIsRegister<T, 0, Args0, Args1, Args2, Args3> as Set<Args0, Args1, Args2, Args3, U>>::set(
        masm, args, args_3, args_4, args_5,
    );
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<N>() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_baseline_assembler_u32<Args2: Copy, T: Copy>(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: Args2,
) where
    T: Push<Args2> + PushReverse<Args2>,
{
    check_args::<Register, u32, Args2>(masm, args, args_3, args_4);
    ArgumentSettingHelperIsRegister_3::<CallTrampolineBaselineCompactDescriptor, 0, Register, u32, Args2>::set::<
        1,
        ArgumentSettingHelper_2<CallTrampolineBaselineCompactDescriptor, 2, Args2>,
        { CallTrampolineBaselineCompactDescriptor::STACK_ARGUMENT_ORDER as i32 },
        T,
    >(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor::<CallTrampolineBaselineCompactDescriptor>::has_context_parameter::<
        { CallTrampolineBaselineCompactDescriptor::NO_CONTEXT },
    >() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_register_construct_with_spread_baseline(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: register_x64::Register,
    args_4: u32,
    args_5: Register,
    args_6: TaggedTaggedIndex,
    args_7: RootIndex,
    args_8: RegisterList,
) {
    check_args_u32(masm, args, args_3, args_4, args_5, args_6, args_7, args_8);
    ArgumentSettingHelperConstructWithSpreadBaselineDescriptor0::set(
        masm, args, args_3, args_4, args_5, args_6, args_7, args_8,
    );
    if StaticCallInterfaceDescriptor::<ConstructWithSpreadBaselineDescriptor>::has_context_parameter::<
        { ConstructWithSpreadBaselineDescriptor::NO_CONTEXT },
    >() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_baseline_assembler<T: Copy, const N: bool>(masm: *mut BaselineAssembler) {
    check_args_2(masm);
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<N>() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_register<Args1: Copy, Args2: Copy, Args3: Copy, T: Copy, const N: bool>(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Args1,
    args_4: Args2,
    args_5: Args3,
    args_6: TaggedTaggedIndex,
) where
    T: Registers<5>,
    BaselineAssembler: Move<Args1> + Move<Args2> + Move<Args3>,
{
    check_args_register::<Args1, Args2, Args3, TaggedTaggedIndex>(masm, args, args_3, args_4, args_5, args_6);
    ArgumentSettingHelperIsRegister_4::<T, 0, Register, Args1, Args2, Args3, TaggedTaggedIndex>::set_tagged_index(
        masm, args, args_3, args_4, args_5, args_6,
    );
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<N>() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_shared_function_info(
    masm: *mut BaselineAssembler,
    args: Handle<SharedFunctionInfo>,
    args_3: register_x64::Register,
) {
    check_args_baseline_assembler_2::<Handle<SharedFunctionInfo>, register_x64::Register>(masm, args, args_3);
    ArgumentSettingHelperFastNewClosureBaselineDescriptor0::set_handle::<1>(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<FastNewClosureBaselineDescriptor>::has_context_parameter::<
        { FastNewClosureBaselineDescriptor::NO_CONTEXT },
    >() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_scope_info<T: Copy>(
    masm: *mut BaselineAssembler,
    args: Handle<ScopeInfo>,
    args_3: u32,
) {
    check_args_baseline_assembler_2::<Handle<ScopeInfo>, u32>(masm, args, args_3);
    ArgumentSettingHelperIsRegister_2::<T, 0, Handle<ScopeInfo>, u32>::set_scope_info(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<{ NO_CONTEXT }>() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_name(
    masm: *mut BaselineAssembler,
    args: Handle<Name>,
    args_3: TaggedTaggedIndex,
) {
    check_args_baseline_assembler_2::<Handle<Name>, TaggedTaggedIndex>(masm, args, args_3);
    ArgumentSettingHelperLoadGlobalBaselineDescriptor0::set_0(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<LoadGlobalBaselineDescriptor>::has_context_parameter::<
        { LoadGlobalBaselineDescriptor::NO_CONTEXT },
    >() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_baseline_assembler_name(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Handle<Name>,
    args_4: TaggedTaggedIndex,
) {
    check_args::<Register, Handle<Name>, TaggedTaggedIndex>(masm, args, args_3, args_4);
    ArgumentSettingHelperLoadBaselineDescriptor0::set_load_baseline_descriptor(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor::<LoadBaselineDescriptor>::has_context_parameter::<
        { LoadBaselineDescriptor::NO_CONTEXT },
    >() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_baseline_assembler_tagged_index(
    masm: *mut BaselineAssembler,
    args: Handle<Name>,
    args_3: TaggedTaggedIndex,
    args_4: TaggedTaggedIndex,
) {
    check_args::<Handle<Name>, TaggedTaggedIndex, TaggedTaggedIndex>(masm, args, args_3, args_4);
    ArgumentSettingHelperLookupBaselineDescriptor0::set_lookup_baseline_descriptor(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor::<LookupBaselineDescriptor>::has_context_parameter::<
        { LookupBaselineDescriptor::NO_CONTEXT },
    >() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_baseline_assembler_register_store_global_ic_baseline(
    masm: *mut BaselineAssembler,
    args: Handle<Name>,
    args_3: register_x64::Register,
    args_4: TaggedTaggedIndex,
) {
    check_args::<Handle<Name>, register_x64::Register, TaggedTaggedIndex>(masm, args, args_3, args_4);
    ArgumentSettingHelperStoreGlobalBaselineDescriptor0::set_store_global_baseline_descriptor(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<StoreGlobalBaselineDescriptor>::has_context_parameter::<
        { StoreGlobalBaselineDescriptor::NO_CONTEXT },
    >() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_register_2<T: Copy, const N: bool>(
    masm: *mut BaselineAssembler,
    args: register_x64::Register,
    args_3: u32,
) {
    check_args_baseline_assembler_2::<register_x64::Register, u32>(masm, args, args_3);
    ArgumentSettingHelperIsRegister_2::<T, 0, register_x64::Register, u32>::set_register_2(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<T>::has_context_parameter::<N>() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn baseline_assembler_options(isolate: *mut Isolate) -> AssemblerOptions {
    let mut options = AssemblerOptions::default(isolate);
    options.builtin_call_jump_mode = if Isolate::is_short_builtin_calls_enabled(isolate) {
        BuiltinCallJumpMode::PCRelative
    } else {
        FALLBACK_BUILTIN_CALL_JUMP_MODE_FOR_BASELINE
    };
    options
}

pub const AVERAGE_BYTECODE_TO_INSTRUCTION_RATIO: i32 = 7;

pub unsafe fn allocate_buffer(bytecodes: DirectHandle<BytecodeArray>) -> UniquePtrAssemblerBuffer {
    let mut estimated_size = CheckedNumeric::<i32>::new();
    estimated_size = BaselineCompiler::estimate_instruction_size(bytecodes.deref());
    let mut raw_estimated_size: i32 = 0;
    if !estimated_size.assign_if_valid::<{ IntegerRepresentation::Signed as i32 }>(&raw mut raw_estimated_size)
        || raw_estimated_size > AssemblerBase::MAXIMAL_BUFFER_SIZE
    {
        V8::fatal_process_out_of_memory(
            std::ptr::null_mut::<Isolate>(),
            c"BaselineCompiler::AllocateBuffer".as_ptr(),
            NO_OOM_DETAILS.p(),
        );
    }
    let rounded_size = round_up_x_i32(raw_estimated_size, (4 * KB) as isize);
    if rounded_size > AssemblerBase::MAXIMAL_BUFFER_SIZE {
        V8::fatal_process_out_of_memory(
            std::ptr::null_mut::<Isolate>(),
            c"BaselineCompiler::AllocateBuffer".as_ptr(),
            NO_OOM_DETAILS.p(),
        );
    }
    new_assembler_buffer(rounded_size)
}

impl BaselineCompiler {
    pub unsafe fn construct(
        this: *mut Self,
        local_isolate: *mut LocalIsolate,
        shared_function_info: Handle<SharedFunctionInfo>,
        bytecode: Handle<BytecodeArray>,
    ) {
        (*this).local_isolate = local_isolate;
        (*this).stats = LocalIsolate::runtime_call_stats(local_isolate);
        (*this).shared_function_info = shared_function_info;
        (*this).interpreter_data = Handle::<HeapObject>::new();
        (*this).bytecode = bytecode;
        Zone::construct(&raw mut (*this).zone, LocalIsolate::allocator(local_isolate), c"BaselineCompiler".as_ptr());
        MacroAssembler::construct_zone_assembler_options(
            &raw mut (*this).masm,
            LocalIsolate::get_main_thread_isolate_unsafe(local_isolate),
            <variant_2<*mut Zone, *mut AccountingAllocator>>::new_2::<*mut Zone>(&raw mut (*this).zone),
            baseline_assembler_options(LocalIsolate::get_main_thread_isolate_unsafe(local_isolate)),
            StrongAlias::<CodeObjectRequiredTag, bool>::from_move(false),
            allocate_buffer(DirectHandle::<BytecodeArray>::from_handle(bytecode)),
        );
        (*this).basm = BaselineAssembler::new(&raw mut (*this).masm);
        BytecodeArrayIterator::construct(&raw mut (*this).iterator, (*this).bytecode, 0);
        (*this).bytecode_offset_table_builder = BytecodeOffsetTableBuilder::new();
        (*this).allow_sparkplug_plus =
            (*V8_FLAGS.p()).sparkplug_plus.to_bool() && LocalIsolate::is_short_builtin_calls_enabled(local_isolate);
        (*this).labels = Zone::allocate_array::<Label>(
            &raw mut (*this).zone,
            BytecodeArray::length((*this).bytecode.arrow().arrow()) as usize,
        );
        BitVector::construct_with_length(
            &raw mut (*this).label_tags,
            2i32.wrapping_mul(BytecodeArray::length((*this).bytecode.arrow().arrow())),
            &raw mut (*this).zone,
        );
        // Empirically determined expected size of the offset table at the 95th %ile,
        // based on the size of the bytecode, to be:
        //
        //   16 + (bytecode size) / 4
        BytecodeOffsetTableBuilder::reserve(
            &raw mut (*this).bytecode_offset_table_builder,
            bit_ceil::<usize>(
                (16 + HeapObject::size((*this).bytecode.arrow().arrow() as *const HeapObject) / 4) as usize,
            ),
        );
    }

    pub unsafe fn generate_code(this: *mut Self) {
        {
            // Mark exception handlers as valid indirect jump targets. This is required
            // when CFI is enabled, to allow indirect jumps into baseline code.
            rt::local!(table = HandlerTable::construct_from_bytecode_array((*this).bytecode.deref()));
            let mut i: u32 = 0;
            while i < HandlerTable::number_of_range_entries(table) {
                Self::mark_indirect_jump_target(this, HandlerTable::get_range_handler(table, i));
                i += 1;
            }
            while !BytecodeArrayIterator::done(&raw const (*this).iterator) {
                Self::pre_visit_single_bytecode(this);
                BytecodeArrayIterator::advance(&raw mut (*this).iterator);
            }
            BytecodeArrayIterator::reset(&raw mut (*this).iterator);
        }
        // No code generated yet.
        (*this).basm.code_entry();
        Self::prologue(this);
        Self::add_position(this);
        while !BytecodeArrayIterator::done(&raw const (*this).iterator) {
            Self::visit_single_bytecode(this);
            Self::add_position(this);
            BytecodeArrayIterator::advance(&raw mut (*this).iterator);
        }
    }

    pub unsafe fn build(this: *mut Self) -> MaybeHandle<Code> {
        let mut desc = CodeDesc::new();
        BaselineAssembler::get_code(&raw mut (*this).basm, (*this).local_isolate, &raw mut desc);
        // Allocate the bytecode offset table.
        let bytecode_offset_table = BytecodeOffsetTableBuilder::to_bytecode_offset_table(
            &raw mut (*this).bytecode_offset_table_builder,
            (*this).local_isolate,
        );
        rt::local!(
            code_builder =
                CodeBuilder::construct_with_local_isolate((*this).local_isolate, &raw const desc, CodeKind::BASELINE)
        );
        CodeBuilder::set_bytecode_offset_table(code_builder, bytecode_offset_table);
        if SharedFunctionInfo::has_interpreter_data(
            (*this).shared_function_info.arrow().arrow(),
            IsolateForSandbox::new::<LocalIsolate>((*this).local_isolate),
        ) {
            // The SFI lives inside the sandbox and may have been mutated between the
            // main-thread snapshot of |bytecode| and this background-thread re-read.
            // Refuse to bake a foreign InterpreterData (whose bytecode_array() does
            // not match the snapshot) into the trusted Code object.
            let interpreter_data = Handle::<InterpreterData>::with_object_local_isolate(
                SharedFunctionInfo::interpreter_data(
                    (*this).shared_function_info.arrow().arrow(),
                    IsolateForSandbox::new::<LocalIsolate>((*this).local_isolate),
                ),
                (*this).local_isolate,
            );
            sbxcheck_eq!(
                InterpreterData::bytecode_array(interpreter_data.arrow().arrow()),
                (*this).bytecode.deref(),
                c"interpreter_data->bytecode_array() == *bytecode_"
            );
            CodeBuilder::set_interpreter_data(
                code_builder,
                HandleInterpreterData::from_handle::<InterpreterData>(interpreter_data),
            );
        } else {
            CodeBuilder::set_interpreter_data(
                code_builder,
                HandleInterpreterData::from_handle::<BytecodeArray>((*this).bytecode),
            );
        }
        CodeBuilder::set_parameter_count(
            code_builder,
            BytecodeArray::parameter_count((*this).bytecode.arrow().arrow()),
        );
        CodeBuilder::try_build(code_builder)
    }

    pub unsafe fn estimate_instruction_size(bytecode: Tagged<BytecodeArray>) -> CheckedNumeric<i32> {
        mul(
            CheckedNumeric::<i32>::from_value(BytecodeArray::length(bytecode.arrow())),
            AVERAGE_BYTECODE_TO_INSTRUCTION_RATIO,
        )
    }

    /// Register operands.
    pub unsafe fn register_operand(this: *mut Self, operand_index: i32) -> Register {
        BytecodeArrayIterator::get_register_operand(Self::iterator(this), operand_index)
    }

    pub unsafe fn load_register(this: *mut Self, output: register_x64::Register, operand_index: i32) {
        BaselineAssembler::load_register(&raw mut (*this).basm, output, Self::register_operand(this, operand_index));
    }

    pub unsafe fn store_register(this: *mut Self, operand_index: i32, value: register_x64::Register) {
        BaselineAssembler::move__3(&raw mut (*this).basm, Self::register_operand(this, operand_index), value);
    }

    pub unsafe fn store_register_pair(
        this: *mut Self,
        operand_index: i32,
        val0: register_x64::Register,
        val1: register_x64::Register,
    ) {
        let pair { first: reg0, second: reg1 } =
            BytecodeArrayIterator::get_register_pair_operand(Self::iterator(this), operand_index);
        BaselineAssembler::store_register(&raw mut (*this).basm, reg0, val0);
        BaselineAssembler::store_register(&raw mut (*this).basm, reg1, val1);
    }

    /// Constant pool operands.
    pub unsafe fn constant<Type: Copy>(this: *mut Self, operand_index: i32) -> Handle<Type> {
        cast::<Handle<Object>, Handle<Type>, Type, Object>(
            BytecodeArrayIterator::get_constant_for_operand_local_isolate(
                Self::iterator(this),
                operand_index,
                (*this).local_isolate,
            ),
        )
    }

    /// Call helpers.
    pub unsafe fn call_builtin_register_2<
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        T: Copy,
        const N: bool,
        const BUILTIN: i32,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
    ) where
        T: Registers<3>,
        BaselineAssembler: Move<Args0> + Move<Args1> + Move<Args2>,
    {
        move_arguments_for_builtin_baseline_assembler_2::<Args0, Args1, Args2, T, N>(
            &raw mut (*this).basm,
            args,
            args_2,
            args_3,
        );
        BaselineAssembler::call_builtin(&raw mut (*this).basm, BUILTIN);
    }

    pub unsafe fn call_builtin_u32_2<T: Copy, const N: bool, const BUILTIN: i32>(
        this: *mut Self,
        args: Register,
        args_2: register_x64::Register,
        args_3: u32,
    ) where
        T: Registers<3>,
    {
        move_arguments_for_builtin_baseline_assembler_register::<T, N>(&raw mut (*this).basm, args, args_2, args_3);
        BaselineAssembler::call_builtin(&raw mut (*this).basm, BUILTIN);
    }

    pub unsafe fn call_builtin_register_3<
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        T: Copy,
        const N: bool,
        const BUILTIN: i32,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
    ) where
        BaselineAssembler: Move<Args0> + Move<Args1> + Move<Args2>,
    {
        move_arguments_for_builtin_baseline_assembler_3::<Args0, Args1, Args2, T, N>(
            &raw mut (*this).basm,
            args,
            args_2,
            args_3,
        );
        BaselineAssembler::call_builtin(&raw mut (*this).basm, BUILTIN);
    }

    pub unsafe fn call_builtin_3<Args0: Copy, T: Copy, const N: i32, U: Copy, const M: bool, const BUILTIN: i32>(
        this: *mut Self,
        args: Args0,
    ) where
        T: Set_2<Args0, N, ()>,
    {
        move_arguments_for_builtin_2::<Args0, T, N, U, M>(&raw mut (*this).basm, args);
        BaselineAssembler::call_builtin(&raw mut (*this).basm, BUILTIN);
    }

    pub unsafe fn call_builtin_4<
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        Args3: Copy,
        Args4: Copy,
        Args5: Copy,
        T: Copy,
        const N: i32,
        const M: i32,
        const K: bool,
        const BUILTIN: i32,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
    ) where
        ArgumentSettingHelperIsRegister_5<T, 0, Args0, Args1, Args2, Args3, Args4, Args5>:
            Set_3<Args0, Args1, Args2, Args3, Args4, Args5, N, M>,
    {
        move_arguments_for_builtin_3::<Args0, Args1, Args2, Args3, Args4, Args5, T, N, M, K>(
            &raw mut (*this).basm,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        BaselineAssembler::call_builtin(&raw mut (*this).basm, BUILTIN);
    }

    pub unsafe fn call_builtin<Args0: Copy, Args1: Copy, T: Copy, const N: bool, const BUILTIN: i32>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) where
        BaselineAssembler: Move<Args0> + Move<Args1>,
    {
        move_arguments_for_builtin_4::<Args0, Args1, T, N>(&raw mut (*this).basm, args, args_2);
        BaselineAssembler::call_builtin(&raw mut (*this).basm, BUILTIN);
    }

    pub unsafe fn call_builtin_register<
        Args2: Copy,
        Args3: Copy,
        Args4: Copy,
        T: Copy,
        U: Copy,
        const N: bool,
        const BUILTIN: i32,
    >(
        this: *mut Self,
        args: Register,
        args_2: u32,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
    ) where
        ArgumentSettingHelperIsRegister<T, 1, u32, Args2, Args3, Args4>: Set<u32, Args2, Args3, Args4, U>,
    {
        move_arguments_for_builtin_u32::<Args2, Args3, Args4, T, U, N>(
            &raw mut (*this).basm,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        BaselineAssembler::call_builtin(&raw mut (*this).basm, BUILTIN);
    }

    pub unsafe fn call_builtin_5<
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        Args3: Copy,
        T: Copy,
        U: Copy,
        const N: bool,
        const BUILTIN: i32,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
    ) where
        ArgumentSettingHelperIsRegister<T, 0, Args0, Args1, Args2, Args3>: Set<Args0, Args1, Args2, Args3, U>,
    {
        move_arguments_for_builtin::<Args0, Args1, Args2, Args3, T, U, N>(
            &raw mut (*this).basm,
            args,
            args_2,
            args_3,
            args_4,
        );
        BaselineAssembler::call_builtin(&raw mut (*this).basm, BUILTIN);
    }

    pub unsafe fn call_builtin_u32<Args2: Copy, T: Copy, const BUILTIN: i32>(
        this: *mut Self,
        args: Register,
        args_2: u32,
        args_3: Args2,
    ) where
        T: Push<Args2> + PushReverse<Args2>,
    {
        move_arguments_for_builtin_baseline_assembler_u32::<Args2, T>(&raw mut (*this).basm, args, args_2, args_3);
        BaselineAssembler::call_builtin(&raw mut (*this).basm, BUILTIN);
    }

    pub unsafe fn call_builtin_2<T: Copy, const N: bool, const BUILTIN: i32>(this: *mut Self) {
        move_arguments_for_builtin_baseline_assembler::<T, N>(&raw mut (*this).basm);
        BaselineAssembler::call_builtin(&raw mut (*this).basm, BUILTIN);
    }

    pub unsafe fn call_builtin_register_4<
        Args1: Copy,
        Args2: Copy,
        Args3: Copy,
        T: Copy,
        const N: bool,
        const BUILTIN: i32,
    >(
        this: *mut Self,
        args: Register,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: TaggedTaggedIndex,
    ) where
        T: Registers<5>,
        BaselineAssembler: Move<Args1> + Move<Args2> + Move<Args3>,
    {
        move_arguments_for_builtin_register::<Args1, Args2, Args3, T, N>(
            &raw mut (*this).basm,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        BaselineAssembler::call_builtin(&raw mut (*this).basm, BUILTIN);
    }

    pub unsafe fn call_builtin_scope_info<T: Copy, const BUILTIN: i32>(
        this: *mut Self,
        args: Handle<ScopeInfo>,
        args_2: u32,
    ) {
        move_arguments_for_builtin_scope_info::<T>(&raw mut (*this).basm, args, args_2);
        BaselineAssembler::call_builtin(&raw mut (*this).basm, BUILTIN);
    }

    pub unsafe fn call_builtin_name<const BUILTIN: i32>(
        this: *mut Self,
        args: Handle<Name>,
        args_2: TaggedTaggedIndex,
    ) {
        move_arguments_for_builtin_name(&raw mut (*this).basm, args, args_2);
        BaselineAssembler::call_builtin(&raw mut (*this).basm, BUILTIN);
    }

    pub unsafe fn call_builtin_tagged_index_name<const BUILTIN: i32>(
        this: *mut Self,
        args: Register,
        args_2: Handle<Name>,
        args_3: TaggedTaggedIndex,
    ) {
        move_arguments_for_builtin_baseline_assembler_name(&raw mut (*this).basm, args, args_2, args_3);
        BaselineAssembler::call_builtin(&raw mut (*this).basm, BUILTIN);
    }

    pub unsafe fn call_builtin_tagged_index_tagged_index<const BUILTIN: i32>(
        this: *mut Self,
        args: Handle<Name>,
        args_2: TaggedTaggedIndex,
        args_3: TaggedTaggedIndex,
    ) {
        move_arguments_for_builtin_baseline_assembler_tagged_index(&raw mut (*this).basm, args, args_2, args_3);
        BaselineAssembler::call_builtin(&raw mut (*this).basm, BUILTIN);
    }

    pub unsafe fn call_builtin_register_u32<T: Copy, const N: bool, const BUILTIN: i32>(
        this: *mut Self,
        args: register_x64::Register,
        args_2: u32,
    ) {
        move_arguments_for_builtin_register_2::<T, N>(&raw mut (*this).basm, args, args_2);
        BaselineAssembler::call_builtin(&raw mut (*this).basm, BUILTIN);
    }

    pub unsafe fn call_runtime_3<Args0: Copy, Args1: Copy>(
        this: *mut Self,
        function: FunctionId,
        args: Args0,
        args_3: Args1,
    ) where
        PushHelper<Args0>: Push<Args0>,
        PushHelper<Args1>: Push<Args1>,
    {
        BaselineAssembler::load_context(&raw mut (*this).basm, CONTEXT_REGISTER);
        let nargs = BaselineAssembler::push_3::<Args0, Args1, PushHelper<Args1>>(&raw mut (*this).basm, args, args_3);
        BaselineAssembler::call_runtime(&raw mut (*this).basm, function, nargs);
    }

    pub unsafe fn call_runtime<Args0: Copy, T: Copy>(this: *mut Self, function: FunctionId, args: Args0)
    where
        T: Push<Args0>,
    {
        BaselineAssembler::load_context(&raw mut (*this).basm, CONTEXT_REGISTER);
        let nargs = BaselineAssembler::push::<Args0, T>(&raw mut (*this).basm, args);
        BaselineAssembler::call_runtime(&raw mut (*this).basm, function, nargs);
    }

    pub unsafe fn build_exponentiate<LhsArg: Copy, RhsArg: Copy, const GENERIC_BUILTIN: i32>(
        this: *mut Self,
        lhs: LhsArg,
        rhs: RhsArg,
    ) where
        BaselineAssembler: Move<LhsArg> + Move<RhsArg>,
    {
        let feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        if (*this).allow_sparkplug_plus {
            match BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            )) {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        LhsArg,
                        RhsArg,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        581,
                    >(this, lhs, rhs, feedback_index_offset);
                    return;
                }
                BinaryOperationFeedbackType::SignedSmall | BinaryOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        LhsArg,
                        RhsArg,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        582,
                    >(this, lhs, rhs, feedback_index_offset);
                    return;
                }
                _ => {}
            }
        }
        Self::call_builtin_register_2::<
            LhsArg,
            RhsArg,
            i32,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
            { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
            GENERIC_BUILTIN,
        >(this, lhs, rhs, feedback_index_offset);
    }

    /// Emits an inlined Smi Add/Sub/And/Or/Xor/ShiftRight followed by a slow-path
    /// call to |kSmiBuiltin|.
    pub unsafe fn try_emit_inline_smi_binary_operation_2<
        const OPERATION: u8,
        const SMI_BUILTIN: i32,
        const GENERIC_BUILTIN: i32,
    >(
        this: *mut Self,
        feedback_type: BinaryOperationFeedbackType,
        feedback_index_offset: i32,
        lhs: register_x64::Register,
        rhs: TaggedSmi,
    ) -> bool {
        if !(*V8_FLAGS.p()).sparkplug_inline_smi.to_bool()
            || !matches!(feedback_type, BinaryOperationFeedbackType::SignedSmall)
        {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        BaselineAssembler::jump_if_not_smi(&raw mut (*this).basm, lhs, &raw mut slow, LabelDistance::Near);
        BaselineAssembler::smi_add_sub_and_jump_if_overflow(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            lhs,
            rhs,
            Operation::operation(OPERATION),
            &raw mut slow,
            LabelDistance::Near,
        );
        BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Near);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut slow);
        if (*this).allow_sparkplug_plus {
            Self::call_builtin_register_2::<
                register_x64::Register,
                TaggedSmi,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                SMI_BUILTIN,
            >(this, lhs, rhs, feedback_index_offset);
        } else {
            Self::call_builtin_register_2::<
                register_x64::Register,
                TaggedSmi,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                GENERIC_BUILTIN,
            >(this, lhs, rhs, feedback_index_offset);
        }
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
        true
    }

    pub unsafe fn try_emit_inline_smi_binary_operation<
        const OPERATION: u8,
        const SMI_BUILTIN: i32,
        const GENERIC_BUILTIN: i32,
    >(
        this: *mut Self,
        feedback_type: BinaryOperationFeedbackType,
        feedback_index_offset: i32,
        lhs: register_x64::Register,
        rhs: TaggedSmi,
    ) -> bool {
        if !(*V8_FLAGS.p()).sparkplug_inline_smi.to_bool()
            || !matches!(feedback_type, BinaryOperationFeedbackType::SignedSmall)
        {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        BaselineAssembler::jump_if_not_smi(&raw mut (*this).basm, lhs, &raw mut slow, LabelDistance::Near);
        BaselineAssembler::smi_bitwise_op(&raw mut (*this).basm, lhs, rhs, Operation::operation(OPERATION));
        BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Near);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut slow);
        if (*this).allow_sparkplug_plus {
            Self::call_builtin_register_2::<
                register_x64::Register,
                TaggedSmi,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                SMI_BUILTIN,
            >(this, lhs, rhs, feedback_index_offset);
        } else {
            Self::call_builtin_register_2::<
                register_x64::Register,
                TaggedSmi,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                GENERIC_BUILTIN,
            >(this, lhs, rhs, feedback_index_offset);
        }
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
        true
    }

    /// Emits an inlined Smi Inc/Dec for |Operation|, followed by a slow-path
    /// call to |kSmiBuiltin|. Returns false without emitting anything when
    /// inlining is disabled or when the compile-time embedded feedback hint is not
    /// exactly SignedSmall.
    pub unsafe fn try_emit_inline_smi_unary<const OPERATION: u8, const SMI_BUILTIN: i32, const GENERIC_BUILTIN: i32>(
        this: *mut Self,
        feedback_type: BinaryOperationFeedbackType,
        feedback_index_offset: i32,
    ) -> bool {
        if !(*V8_FLAGS.p()).sparkplug_inline_smi.to_bool() {
            return false;
        }
        if !matches!(feedback_type, BinaryOperationFeedbackType::SignedSmall) {
            return false;
        }
        let delta: i32 = if OPERATION as u8 == Operation::Increment as u8 { 1 } else { -1 };
        let mut slow = Label::new();
        let mut done = Label::new();
        BaselineAssembler::jump_if_not_smi(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            &raw mut slow,
            LabelDistance::Near,
        );
        // Smi overflow bails out so that the stub records kNumber for the patcher.
        BaselineAssembler::smi_add_constant_and_jump_if_overflow(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            delta,
            &raw mut slow,
            LabelDistance::Near,
        );
        BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Far);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut slow);
        if (*this).allow_sparkplug_plus {
            Self::call_builtin::<
                register_x64::Register,
                i32,
                UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                SMI_BUILTIN,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        } else {
            Self::call_builtin::<
                register_x64::Register,
                i32,
                UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                GENERIC_BUILTIN,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
        true
    }

    pub unsafe fn build_call<Args0: Copy, T: Copy, const N: i32, const M: i32>(
        this: *mut Self,
        slot: u32,
        arg_count: u32,
        args: Args0,
    ) where
        T: Push<Args0> + PushReverse<Args0>,
    {
        let mut bitfield: u32 = 0;
        if CallTrampolineBaselineCompactDescriptor::encode_bit_field(arg_count, slot as usize, &raw mut bitfield) {
            Self::call_builtin_u32::<Args0, T, N>(
                this,
                /* kFunction */ Self::register_operand(this, 0),
                /* ActualArgumentsCount | kSlot */ bitfield,
                args,
            ); // Arguments
        } else {
            Self::call_builtin_5::<
                Register,
                u32,
                u32,
                Args0,
                CallTrampolineBaselineDescriptor,
                T,
                { CallTrampolineBaselineDescriptor::NO_CONTEXT },
                M,
            >(
                this,
                /* kFunction */ Self::register_operand(this, 0),
                /* ActualArgumentsCount */ arg_count,
                /* kSlot */ slot,
                args,
            ); // Arguments
        }
    }

    pub unsafe fn build_call_register<Args0: Copy, const N: i32, const M: i32>(
        this: *mut Self,
        slot: u32,
        arg_count: u32,
        args: Args0,
        args_4: Register,
        args_5: Register,
    ) where
        PushHelper<Args0>: Push<Args0>,
        *mut MacroAssembler: PushSingle<Args0>,
    {
        let mut bitfield: u32 = 0;
        if CallTrampolineBaselineCompactDescriptor::encode_bit_field(arg_count, slot as usize, &raw mut bitfield) {
            Self::call_builtin_register::<
                Args0,
                Register,
                Register,
                CallTrampolineBaselineCompactDescriptor,
                (),
                { CallTrampolineBaselineCompactDescriptor::NO_CONTEXT },
                N,
            >(
                this,
                /* kFunction */ Self::register_operand(this, 0),
                /* ActualArgumentsCount | kSlot */ bitfield,
                args,
                args_4,
                args_5,
            ); // Arguments
        } else {
            Self::call_builtin_4::<
                Register,
                u32,
                u32,
                Args0,
                Register,
                Register,
                CallTrampolineBaselineDescriptor,
                1,
                2,
                { CallTrampolineBaselineDescriptor::NO_CONTEXT },
                M,
            >(
                this,
                /* kFunction */ Self::register_operand(this, 0),
                /* ActualArgumentsCount */ arg_count,
                /* kSlot */ slot,
                args,
                args_4,
                args_5,
            ); // Arguments
        }
    }

    pub unsafe fn build_call_2<Args0: Copy, Args1: Copy, T: Copy, const N: i32, const M: i32>(
        this: *mut Self,
        slot: u32,
        arg_count: u32,
        args: Args0,
        args_4: Args1,
    ) where
        PushHelper<Args0>: Push<Args0>,
        T: Push<Args1> + PushReverse<Args1>,
        *mut MacroAssembler: PushSingle<Args0>,
    {
        let mut bitfield: u32 = 0;
        if CallTrampolineBaselineCompactDescriptor::encode_bit_field(arg_count, slot as usize, &raw mut bitfield) {
            Self::call_builtin_5::<
                Register,
                u32,
                Args0,
                Args1,
                CallTrampolineBaselineCompactDescriptor,
                T,
                { CallTrampolineBaselineCompactDescriptor::NO_CONTEXT },
                N,
            >(
                this,
                /* kFunction */ Self::register_operand(this, 0),
                /* ActualArgumentsCount | kSlot */ bitfield,
                args,
                args_4,
            ); // Arguments
        } else {
            Self::call_builtin_register::<
                u32,
                Args0,
                Args1,
                CallTrampolineBaselineDescriptor,
                T,
                { CallTrampolineBaselineDescriptor::NO_CONTEXT },
                M,
            >(
                this,
                /* kFunction */ Self::register_operand(this, 0),
                /* ActualArgumentsCount */ arg_count,
                /* kSlot */ slot,
                args,
                args_4,
            ); // Arguments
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
        this: *mut Self,
        feedback_type: CompareOperationFeedbackType,
        feedback_index_offset: i32,
    ) -> bool
    where
        __policy_func_140:
            Construct_4<BaselineCompilerTryEmitInlineSmiCompareClosure_2<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>>,
    {
        if !(*V8_FLAGS.p()).sparkplug_inline_smi.to_bool() {
            return false;
        }
        if !matches!(feedback_type, CompareOperationFeedbackType::SignedSmall) {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let mut candidate = Self::get_compare_branch_candidate(this);
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let mut lhs = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::move_(&raw mut (*this).basm, lhs, Self::register_operand(this, 0));
        // Equal Smis have identical tagged values, so check lhs first and let a
        // tagged-equal hit return true without checking rhs. Only the not-equal
        // edge needs to verify rhs before returning false.
        BaselineAssembler::jump_if_not_smi(&raw mut (*this).basm, lhs, &raw mut slow, LabelDistance::Near);
        let jump_if_true = BaselineCompilerTryEmitInlineSmiCompareClosure_2::<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN> {
            this_: this,
            lhs: &raw mut lhs,
            slow: &raw mut slow,
        };
        if candidate.to_bool() {
            BaselineCompilerTryEmitInlineSmiCompareClosure_2::<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>::call(
                &raw const jump_if_true,
                &raw mut if_true,
                LabelDistance::Near,
            );
            BaselineAssembler::load_root(
                &raw mut (*this).basm,
                INTERPRETER_ACCUMULATOR_REGISTER,
                RootIndex::FalseValue,
            );
            BaselineAssembler::jump(
                &raw mut (*this).basm,
                Self::ensure_label(
                    this,
                    (*optional::<CompareBranchCandidate>::arrow_mut_2(&raw mut candidate)).false_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::from_move(false),
                ),
                LabelDistance::Far,
            );
            BaselineAssembler::bind(&raw mut (*this).basm, &raw mut if_true);
            BaselineAssembler::load_root(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
            BaselineAssembler::jump(
                &raw mut (*this).basm,
                Self::ensure_label(
                    this,
                    (*optional::<CompareBranchCandidate>::arrow_mut_2(&raw mut candidate)).true_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::from_move(false),
                ),
                LabelDistance::Far,
            );
        } else {
            {
                rt::temp!(t, function_87);
                function_87::construct::<
                    BaselineCompilerTryEmitInlineSmiCompareClosure_2<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>,
                >(t.p(), jump_if_true);
                Self::select_boolean_constant(this, INTERPRETER_ACCUMULATOR_REGISTER, t.live());
            }
            BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Far);
        }
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut slow);
        if (*this).allow_sparkplug_plus {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                CompareWithEmbeddedFeedbackOffsetDescriptor,
                { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                SMI_BUILTIN,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                CompareWithEmbeddedFeedbackOffsetDescriptor,
                { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                GENERIC_BUILTIN,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
        true
    }

    pub unsafe fn try_emit_inline_smi_compare<const OPERATION: u8, const SMI_BUILTIN: i32, const GENERIC_BUILTIN: i32>(
        this: *mut Self,
        feedback_type: CompareOperationFeedbackType,
        feedback_index_offset: i32,
    ) -> bool
    where
        BaselineCompilerTryEmitInlineSmiCompareClosure<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>:
            Call<*mut Label, LabelDistance>,
        __policy_func_140:
            Construct_4<BaselineCompilerTryEmitInlineSmiCompareClosure<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>>,
    {
        if !(*V8_FLAGS.p()).sparkplug_inline_smi.to_bool() {
            return false;
        }
        if !matches!(feedback_type, CompareOperationFeedbackType::SignedSmall) {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let mut candidate = Self::get_compare_branch_candidate(this);
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let mut lhs = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::move_(&raw mut (*this).basm, lhs, Self::register_operand(this, 0));
        BaselineAssembler::jump_if_not_both_smi(
            &raw mut (*this).basm,
            lhs,
            INTERPRETER_ACCUMULATOR_REGISTER,
            &raw mut slow,
            LabelDistance::Near,
        );
        let jump_if_true = BaselineCompilerTryEmitInlineSmiCompareClosure::<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN> {
            this_: this,
            lhs: &raw mut lhs,
        };
        if candidate.to_bool() {
            <BaselineCompilerTryEmitInlineSmiCompareClosure<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN> as Call<
                *mut Label,
                LabelDistance,
            >>::call(&raw const jump_if_true, &raw mut if_true, LabelDistance::Near);
            BaselineAssembler::load_root(
                &raw mut (*this).basm,
                INTERPRETER_ACCUMULATOR_REGISTER,
                RootIndex::FalseValue,
            );
            BaselineAssembler::jump(
                &raw mut (*this).basm,
                Self::ensure_label(
                    this,
                    (*optional::<CompareBranchCandidate>::arrow_mut_2(&raw mut candidate)).false_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::from_move(false),
                ),
                LabelDistance::Far,
            );
            BaselineAssembler::bind(&raw mut (*this).basm, &raw mut if_true);
            BaselineAssembler::load_root(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
            BaselineAssembler::jump(
                &raw mut (*this).basm,
                Self::ensure_label(
                    this,
                    (*optional::<CompareBranchCandidate>::arrow_mut_2(&raw mut candidate)).true_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::from_move(false),
                ),
                LabelDistance::Far,
            );
        } else {
            {
                rt::temp!(t, function_87);
                function_87::construct::<
                    BaselineCompilerTryEmitInlineSmiCompareClosure<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>,
                >(t.p(), jump_if_true);
                Self::select_boolean_constant(this, INTERPRETER_ACCUMULATOR_REGISTER, t.live());
            }
            BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Far);
        }
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut slow);
        if (*this).allow_sparkplug_plus {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                CompareWithEmbeddedFeedbackOffsetDescriptor,
                { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                SMI_BUILTIN,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                CompareWithEmbeddedFeedbackOffsetDescriptor,
                { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                GENERIC_BUILTIN,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
        true
    }

    pub unsafe fn constant_smi(this: *mut Self, operand_index: i32) -> TaggedSmi {
        BytecodeArrayIterator::get_constant_at_index_as_smi(Self::iterator(this), operand_index)
    }

    pub unsafe fn load_constant(this: *mut Self, output: register_x64::Register, operand_index: i32) {
        BaselineAssembler::move_heap_object(
            &raw mut (*this).basm,
            output,
            Self::constant::<HeapObject>(this, operand_index),
        );
    }

    /// Immediate value operands.
    pub unsafe fn uint(this: *mut Self, operand_index: i32) -> u32 {
        BytecodeArrayIterator::get_unsigned_immediate_operand(Self::iterator(this), operand_index)
    }

    pub unsafe fn int(this: *mut Self, operand_index: i32) -> i32 {
        BytecodeArrayIterator::get_immediate_operand(Self::iterator(this), operand_index)
    }

    pub unsafe fn constant_pool_index(this: *mut Self, operand_index: i32) -> u32 {
        BytecodeArrayIterator::get_constant_pool_index_operand(Self::iterator(this), operand_index)
    }

    pub unsafe fn feedback_slot(this: *mut Self, operand_index: i32) -> u32 {
        BytecodeArrayIterator::get_feedback_slot_operand(Self::iterator(this), operand_index)
    }

    pub unsafe fn context_slot(this: *mut Self, operand_index: i32) -> u32 {
        BytecodeArrayIterator::get_context_slot_operand(Self::iterator(this), operand_index)
    }

    pub unsafe fn coverage_slot(this: *mut Self, operand_index: i32) -> u32 {
        BytecodeArrayIterator::get_coverage_slot_operand(Self::iterator(this), operand_index)
    }

    pub unsafe fn flag8(this: *mut Self, operand_index: i32) -> u32 {
        BytecodeArrayIterator::get_flag8_operand(Self::iterator(this), operand_index)
    }

    pub unsafe fn flag16(this: *mut Self, operand_index: i32) -> u32 {
        BytecodeArrayIterator::get_flag16_operand(Self::iterator(this), operand_index)
    }

    pub unsafe fn embedded_feedback(this: *mut Self, operand_index: i32) -> u8 {
        BytecodeArrayIterator::get_embedded_feedback(Self::iterator(this), operand_index)
    }

    pub unsafe fn register_count(this: *mut Self, operand_index: i32) -> u32 {
        BytecodeArrayIterator::get_register_count_operand(Self::iterator(this), operand_index)
    }

    pub unsafe fn constant_pool_index_as_tagged(this: *mut Self, operand_index: i32) -> TaggedTaggedIndex {
        TaggedIndex::from_intptr(Self::constant_pool_index(this, operand_index) as isize)
    }

    pub unsafe fn feedback_slot_as_tagged(this: *mut Self, operand_index: i32) -> TaggedTaggedIndex {
        TaggedIndex::from_intptr(Self::feedback_slot(this, operand_index) as isize)
    }

    pub unsafe fn context_slot_as_tagged(this: *mut Self, operand_index: i32) -> TaggedTaggedIndex {
        TaggedIndex::from_intptr(Self::context_slot(this, operand_index) as isize)
    }

    pub unsafe fn coverage_slot_as_tagged(this: *mut Self, operand_index: i32) -> TaggedTaggedIndex {
        TaggedIndex::from_intptr(Self::coverage_slot(this, operand_index) as isize)
    }

    pub unsafe fn uint_as_tagged(this: *mut Self, operand_index: i32) -> TaggedTaggedIndex {
        TaggedIndex::from_intptr(Self::uint(this, operand_index) as isize)
    }

    pub unsafe fn constant_pool_index_as_smi(this: *mut Self, operand_index: i32) -> TaggedSmi {
        Smi::from_int(Self::constant_pool_index(this, operand_index) as i32)
    }

    pub unsafe fn feedback_slot_as_smi(this: *mut Self, operand_index: i32) -> TaggedSmi {
        Smi::from_int(Self::feedback_slot(this, operand_index) as i32)
    }

    pub unsafe fn context_slot_as_smi(this: *mut Self, operand_index: i32) -> TaggedSmi {
        Smi::from_int(Self::context_slot(this, operand_index) as i32)
    }

    pub unsafe fn coverage_slot_as_smi(this: *mut Self, operand_index: i32) -> TaggedSmi {
        Smi::from_int(Self::coverage_slot(this, operand_index) as i32)
    }

    pub unsafe fn abort_reason_as_smi(this: *mut Self, operand_index: i32) -> TaggedSmi {
        Smi::from_enum_abort_reason(BytecodeArrayIterator::get_abort_reason_operand(
            Self::iterator(this),
            operand_index,
        ))
    }

    pub unsafe fn int_as_smi(this: *mut Self, operand_index: i32) -> TaggedSmi {
        Smi::from_int(Self::int(this, operand_index))
    }

    pub unsafe fn uint_as_smi(this: *mut Self, operand_index: i32) -> TaggedSmi {
        Smi::from_int(Self::uint(this, operand_index) as i32)
    }

    pub unsafe fn flag8_as_smi(this: *mut Self, operand_index: i32) -> TaggedSmi {
        Smi::from_int(Self::flag8(this, operand_index) as i32)
    }

    pub unsafe fn flag16_as_smi(this: *mut Self, operand_index: i32) -> TaggedSmi {
        Smi::from_int(Self::flag16(this, operand_index) as i32)
    }

    /// Feedback vector.
    pub unsafe fn feedback_vector(this: *mut Self) -> Operand {
        BaselineAssembler::feedback_vector_operand(&raw mut (*this).basm)
    }

    pub unsafe fn load_feedback_vector(this: *mut Self, output: register_x64::Register) {
        BaselineAssembler::move_operand(
            &raw mut (*this).basm,
            output,
            BaselineAssembler::feedback_vector_operand(&raw mut (*this).basm),
        );
    }

    pub unsafe fn load_closure_feedback_array(this: *mut Self, output: register_x64::Register) {
        Self::load_feedback_vector(this, output);
        BaselineAssembler::load_tagged_field(
            &raw mut (*this).basm,
            output,
            output,
            offset_of!(FeedbackVector, closure_feedback_cell_array) as i32,
        );
    }

    // Misc. helpers.

    /// Select the root boolean constant based on the jump in the given
    /// `jump_func` -- the function should jump to the given label if we want to
    /// select "true", otherwise it should fall through.
    pub unsafe fn select_boolean_constant(
        this: *mut Self,
        output: register_x64::Register,
        jump_func: *mut function_87,
    ) {
        let mut done = Label::new();
        let mut set_true = Label::new();
        function_87::call_fn(jump_func, &raw mut set_true, LabelDistance::Near);
        BaselineAssembler::load_root(&raw mut (*this).basm, output, RootIndex::FalseValue);
        BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Near);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut set_true);
        BaselineAssembler::load_root(&raw mut (*this).basm, output, RootIndex::TrueValue);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
    }

    /// Position mapping.
    pub unsafe fn add_position(this: *mut Self) {
        BytecodeOffsetTableBuilder::add_position(
            &raw mut (*this).bytecode_offset_table_builder,
            (*this).basm.pc_offset() as usize,
        );
    }

    pub unsafe fn pre_visit_single_bytecode(this: *mut Self) {
        match BytecodeArrayIterator::current_bytecode(Self::iterator(this)) {
            Bytecode::JumpLoop => {
                Self::ensure_label(
                    this,
                    BytecodeArrayIterator::get_jump_target_offset(Self::iterator(this)),
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::from_move(true),
                );
            }
            _ => {}
        }
    }

    pub unsafe fn visit_single_bytecode(this: *mut Self) {
        let offset = BytecodeArrayIterator::current_offset(Self::iterator(this));
        if Self::is_jump_target(this, offset) {
            BaselineAssembler::bind(&raw mut (*this).basm, (*this).labels.offset(offset as isize));
        }
        // This is required when CFI is enabled.
        if Self::is_indirect_jump_target(this, offset) {
            BaselineAssembler::jump_target(&raw mut (*this).basm);
        }
        Self::verify_frame(this);
        let bytecode = BytecodeArrayIterator::current_bytecode(Self::iterator(this));
        match bytecode {
            Bytecode::Wide => {
                Self::visit_wide(this);
            }
            Bytecode::ExtraWide => {
                Self::visit_extra_wide(this);
            }
            Bytecode::DebugBreakWide => {
                Self::visit_debug_break_wide(this);
            }
            Bytecode::DebugBreakExtraWide => {
                Self::visit_debug_break_extra_wide(this);
            }
            Bytecode::DebugBreak0 => {
                Self::visit_debug_break0(this);
            }
            Bytecode::DebugBreak1 => {
                Self::visit_debug_break1(this);
            }
            Bytecode::DebugBreak2 => {
                Self::visit_debug_break2(this);
            }
            Bytecode::DebugBreak3 => {
                Self::visit_debug_break3(this);
            }
            Bytecode::DebugBreak4 => {
                Self::visit_debug_break4(this);
            }
            Bytecode::DebugBreak5 => {
                Self::visit_debug_break5(this);
            }
            Bytecode::DebugBreak6 => {
                Self::visit_debug_break6(this);
            }
            Bytecode::Ldar => {
                Self::visit_ldar(this);
            }
            Bytecode::LdaZero => {
                Self::visit_lda_zero(this);
            }
            Bytecode::LdaSmi => {
                Self::visit_lda_smi(this);
            }
            Bytecode::LdaUndefined => {
                Self::visit_lda_undefined(this);
            }
            Bytecode::LdaNull => {
                Self::visit_lda_null(this);
            }
            Bytecode::LdaTheHole => {
                Self::visit_lda_the_hole(this);
            }
            Bytecode::LdaTdzHole => {
                Self::visit_lda_tdz_hole(this);
            }
            Bytecode::LdaTrue => {
                Self::visit_lda_true(this);
            }
            Bytecode::LdaFalse => {
                Self::visit_lda_false(this);
            }
            Bytecode::LdaConstant => {
                Self::visit_lda_constant(this);
            }
            Bytecode::LdaContextSlotNoCell => {
                Self::visit_lda_context_slot_no_cell(this);
            }
            Bytecode::LdaContextSlot => {
                Self::visit_lda_context_slot(this);
            }
            Bytecode::LdaImmutableContextSlot => {
                Self::visit_lda_immutable_context_slot(this);
            }
            Bytecode::LdaCurrentContextSlotNoCell => {
                Self::visit_lda_current_context_slot_no_cell(this);
            }
            Bytecode::LdaCurrentContextSlot => {
                Self::visit_lda_current_context_slot(this);
            }
            Bytecode::LdaImmutableCurrentContextSlot => {
                Self::visit_lda_immutable_current_context_slot(this);
            }
            Bytecode::Star => {
                Self::visit_star(this);
            }
            Bytecode::Mov => {
                Self::visit_mov(this);
            }
            Bytecode::PushContext => {
                Self::visit_push_context(this);
            }
            Bytecode::PopContext => {
                Self::visit_pop_context(this);
            }
            Bytecode::TestReferenceEqual => {
                Self::visit_test_reference_equal(this);
            }
            Bytecode::TestUndetectable => {
                Self::visit_test_undetectable(this);
            }
            Bytecode::TestNull => {
                Self::visit_test_null(this);
            }
            Bytecode::TestUndefined => {
                Self::visit_test_undefined(this);
            }
            Bytecode::TestTypeOf => {
                Self::visit_test_type_of(this);
            }
            Bytecode::LdaGlobal => {
                Self::visit_lda_global(this);
            }
            Bytecode::LdaGlobalInsideTypeof => {
                Self::visit_lda_global_inside_typeof(this);
            }
            Bytecode::StaGlobal => {
                Self::visit_sta_global(this);
            }
            Bytecode::StaContextSlotNoCell => {
                Self::visit_sta_context_slot_no_cell(this);
            }
            Bytecode::StaCurrentContextSlotNoCell => {
                Self::visit_sta_current_context_slot_no_cell(this);
            }
            Bytecode::StaContextSlot => {
                Self::visit_sta_context_slot(this);
            }
            Bytecode::StaCurrentContextSlot => {
                Self::visit_sta_current_context_slot(this);
            }
            Bytecode::LdaLookupSlot => {
                Self::visit_lda_lookup_slot(this);
            }
            Bytecode::LdaLookupContextSlotNoCell => {
                Self::visit_lda_lookup_context_slot_no_cell(this);
            }
            Bytecode::LdaLookupContextSlot => {
                Self::visit_lda_lookup_context_slot(this);
            }
            Bytecode::LdaLookupGlobalSlot => {
                Self::visit_lda_lookup_global_slot(this);
            }
            Bytecode::LdaLookupSlotInsideTypeof => {
                Self::visit_lda_lookup_slot_inside_typeof(this);
            }
            Bytecode::LdaLookupContextSlotNoCellInsideTypeof => {
                Self::visit_lda_lookup_context_slot_no_cell_inside_typeof(this);
            }
            Bytecode::LdaLookupContextSlotInsideTypeof => {
                Self::visit_lda_lookup_context_slot_inside_typeof(this);
            }
            Bytecode::LdaLookupGlobalSlotInsideTypeof => {
                Self::visit_lda_lookup_global_slot_inside_typeof(this);
            }
            Bytecode::StaLookupSlot => {
                Self::visit_sta_lookup_slot(this);
            }
            Bytecode::GetNamedProperty => {
                Self::visit_get_named_property(this);
            }
            Bytecode::GetNamedPropertyFromSuper => {
                Self::visit_get_named_property_from_super(this);
            }
            Bytecode::GetKeyedProperty => {
                Self::visit_get_keyed_property(this);
            }
            Bytecode::GetEnumeratedKeyedProperty => {
                Self::visit_get_enumerated_keyed_property(this);
            }
            Bytecode::GetPrivateField => {
                Self::visit_get_private_field(this);
            }
            Bytecode::LdaModuleVariable => {
                Self::visit_lda_module_variable(this);
            }
            Bytecode::StaModuleVariable => {
                Self::visit_sta_module_variable(this);
            }
            Bytecode::SetNamedProperty => {
                Self::visit_set_named_property(this);
            }
            Bytecode::DefineNamedOwnProperty => {
                Self::visit_define_named_own_property(this);
            }
            Bytecode::DefineNamedOwnPropertyInLiteral => {
                Self::visit_define_named_own_property_in_literal(this);
            }
            Bytecode::SetKeyedProperty => {
                Self::visit_set_keyed_property(this);
            }
            Bytecode::DefineKeyedOwnProperty => {
                Self::visit_define_keyed_own_property(this);
            }
            Bytecode::StaInArrayLiteral => {
                Self::visit_sta_in_array_literal(this);
            }
            Bytecode::DefineKeyedOwnPropertyInLiteral => {
                Self::visit_define_keyed_own_property_in_literal(this);
            }
            Bytecode::SetPrototypeProperties => {
                Self::visit_set_prototype_properties(this);
            }
            Bytecode::SetPrivateField => {
                Self::visit_set_private_field(this);
            }
            Bytecode::Add => {
                Self::visit_add(this);
            }
            Bytecode::Sub => {
                Self::visit_sub(this);
            }
            Bytecode::Mul => {
                Self::visit_mul(this);
            }
            Bytecode::Div => {
                Self::visit_div(this);
            }
            Bytecode::Mod => {
                Self::visit_mod(this);
            }
            Bytecode::Exp => {
                Self::visit_exp(this);
            }
            Bytecode::BitwiseOr => {
                Self::visit_bitwise_or(this);
            }
            Bytecode::BitwiseXor => {
                Self::visit_bitwise_xor(this);
            }
            Bytecode::BitwiseAnd => {
                Self::visit_bitwise_and(this);
            }
            Bytecode::ShiftLeft => {
                Self::visit_shift_left(this);
            }
            Bytecode::ShiftRight => {
                Self::visit_shift_right(this);
            }
            Bytecode::ShiftRightLogical => {
                Self::visit_shift_right_logical(this);
            }
            Bytecode::Add_StringConstant_Internalize => {
                Self::visit_add_string_constant_internalize(this);
            }
            Bytecode::AddSmi => {
                Self::visit_add_smi(this);
            }
            Bytecode::SubSmi => {
                Self::visit_sub_smi(this);
            }
            Bytecode::MulSmi => {
                Self::visit_mul_smi(this);
            }
            Bytecode::DivSmi => {
                Self::visit_div_smi(this);
            }
            Bytecode::ModSmi => {
                Self::visit_mod_smi(this);
            }
            Bytecode::ExpSmi => {
                Self::visit_exp_smi(this);
            }
            Bytecode::BitwiseOrSmi => {
                Self::visit_bitwise_or_smi(this);
            }
            Bytecode::BitwiseXorSmi => {
                Self::visit_bitwise_xor_smi(this);
            }
            Bytecode::BitwiseAndSmi => {
                Self::visit_bitwise_and_smi(this);
            }
            Bytecode::ShiftLeftSmi => {
                Self::visit_shift_left_smi(this);
            }
            Bytecode::ShiftRightSmi => {
                Self::visit_shift_right_smi(this);
            }
            Bytecode::ShiftRightLogicalSmi => {
                Self::visit_shift_right_logical_smi(this);
            }
            Bytecode::Inc => {
                Self::visit_inc(this);
            }
            Bytecode::Dec => {
                Self::visit_dec(this);
            }
            Bytecode::Negate => {
                Self::visit_negate(this);
            }
            Bytecode::BitwiseNot => {
                Self::visit_bitwise_not(this);
            }
            Bytecode::ToBooleanLogicalNot => {
                Self::visit_to_boolean_logical_not(this);
            }
            Bytecode::LogicalNot => {
                Self::visit_logical_not(this);
            }
            Bytecode::TypeOf => {
                Self::visit_type_of(this);
            }
            Bytecode::DeletePropertyStrict => {
                Self::visit_delete_property_strict(this);
            }
            Bytecode::DeletePropertySloppy => {
                Self::visit_delete_property_sloppy(this);
            }
            Bytecode::GetSuperConstructor => {
                Self::visit_get_super_constructor(this);
            }
            Bytecode::FindNonDefaultConstructorOrConstruct => {
                Self::visit_find_non_default_constructor_or_construct(this);
            }
            Bytecode::CallAnyReceiver => {
                Self::visit_call_any_receiver(this);
            }
            Bytecode::CallProperty => {
                Self::visit_call_property(this);
            }
            Bytecode::CallProperty0 => {
                Self::visit_call_property0(this);
            }
            Bytecode::CallProperty1 => {
                Self::visit_call_property1(this);
            }
            Bytecode::CallProperty2 => {
                Self::visit_call_property2(this);
            }
            Bytecode::CallUndefinedReceiver => {
                Self::visit_call_undefined_receiver(this);
            }
            Bytecode::CallUndefinedReceiver0 => {
                Self::visit_call_undefined_receiver0(this);
            }
            Bytecode::CallUndefinedReceiver1 => {
                Self::visit_call_undefined_receiver1(this);
            }
            Bytecode::CallUndefinedReceiver2 => {
                Self::visit_call_undefined_receiver2(this);
            }
            Bytecode::CallWithSpread => {
                Self::visit_call_with_spread(this);
            }
            Bytecode::CallRuntime => {
                Self::visit_call_runtime(this);
            }
            Bytecode::CallRuntimeForPair => {
                Self::visit_call_runtime_for_pair(this);
            }
            Bytecode::CallJSRuntime => {
                Self::visit_call_js_runtime(this);
            }
            Bytecode::InvokeIntrinsic => {
                Self::visit_invoke_intrinsic(this);
            }
            Bytecode::Construct => {
                Self::visit_construct(this);
            }
            Bytecode::ConstructWithSpread => {
                Self::visit_construct_with_spread(this);
            }
            Bytecode::ConstructForwardAllArgs => {
                Self::visit_construct_forward_all_args(this);
            }
            Bytecode::TestEqual => {
                Self::visit_test_equal(this);
            }
            Bytecode::TestEqualStrict => {
                Self::visit_test_equal_strict(this);
            }
            Bytecode::TestLessThan => {
                Self::visit_test_less_than(this);
            }
            Bytecode::TestGreaterThan => {
                Self::visit_test_greater_than(this);
            }
            Bytecode::TestLessThanOrEqual => {
                Self::visit_test_less_than_or_equal(this);
            }
            Bytecode::TestGreaterThanOrEqual => {
                Self::visit_test_greater_than_or_equal(this);
            }
            Bytecode::TestInstanceOf => {
                Self::visit_test_instance_of(this);
            }
            Bytecode::TestIn => {
                Self::visit_test_in(this);
            }
            Bytecode::ToName => {
                Self::visit_to_name(this);
            }
            Bytecode::ToNumber => {
                Self::visit_to_number(this);
            }
            Bytecode::ToNumeric => {
                Self::visit_to_numeric(this);
            }
            Bytecode::ToObject => {
                Self::visit_to_object(this);
            }
            Bytecode::ToString => {
                Self::visit_to_string(this);
            }
            Bytecode::ToBoolean => {
                Self::visit_to_boolean(this);
            }
            Bytecode::CreateRegExpLiteral => {
                Self::visit_create_regexp_literal(this);
            }
            Bytecode::CreateArrayLiteral => {
                Self::visit_create_array_literal(this);
            }
            Bytecode::CreateArrayFromIterable => {
                Self::visit_create_array_from_iterable(this);
            }
            Bytecode::CreateEmptyArrayLiteral => {
                Self::visit_create_empty_array_literal(this);
            }
            Bytecode::CreateObjectLiteral => {
                Self::visit_create_object_literal(this);
            }
            Bytecode::CreateEmptyObjectLiteral => {
                Self::visit_create_empty_object_literal(this);
            }
            Bytecode::CloneObject => {
                Self::visit_clone_object(this);
            }
            Bytecode::GetTemplateObject => {
                Self::visit_get_template_object(this);
            }
            Bytecode::CreateClosure => {
                Self::visit_create_closure(this);
            }
            Bytecode::CreateBlockContext => {
                Self::visit_create_block_context(this);
            }
            Bytecode::CreateCatchContext => {
                Self::visit_create_catch_context(this);
            }
            Bytecode::CreateFunctionContext => {
                Self::visit_create_function_context(this);
            }
            Bytecode::CreateFunctionContextWithCells => {
                Self::visit_create_function_context_with_cells(this);
            }
            Bytecode::CreateEvalContext => {
                Self::visit_create_eval_context(this);
            }
            Bytecode::CreateWithContext => {
                Self::visit_create_with_context(this);
            }
            Bytecode::CreateMappedArguments => {
                Self::visit_create_mapped_arguments(this);
            }
            Bytecode::CreateUnmappedArguments => {
                Self::visit_create_unmapped_arguments(this);
            }
            Bytecode::CreateRestParameter => {
                Self::visit_create_rest_parameter(this);
            }
            Bytecode::JumpLoop => {
                Self::visit_jump_loop(this);
            }
            Bytecode::Jump => {
                Self::visit_jump(this);
            }
            Bytecode::JumpConstant => {
                Self::visit_jump_constant(this);
            }
            Bytecode::JumpIfNullConstant => {
                Self::visit_jump_if_null_constant(this);
            }
            Bytecode::JumpIfNotNullConstant => {
                Self::visit_jump_if_not_null_constant(this);
            }
            Bytecode::JumpIfUndefinedConstant => {
                Self::visit_jump_if_undefined_constant(this);
            }
            Bytecode::JumpIfNotUndefinedConstant => {
                Self::visit_jump_if_not_undefined_constant(this);
            }
            Bytecode::JumpIfUndefinedOrNullConstant => {
                Self::visit_jump_if_undefined_or_null_constant(this);
            }
            Bytecode::JumpIfTrueConstant => {
                Self::visit_jump_if_true_constant(this);
            }
            Bytecode::JumpIfFalseConstant => {
                Self::visit_jump_if_false_constant(this);
            }
            Bytecode::JumpIfJSReceiverConstant => {
                Self::visit_jump_if_js_receiver_constant(this);
            }
            Bytecode::JumpIfForInDoneConstant => {
                Self::visit_jump_if_for_in_done_constant(this);
            }
            Bytecode::JumpIfToBooleanTrueConstant => {
                Self::visit_jump_if_to_boolean_true_constant(this);
            }
            Bytecode::JumpIfToBooleanFalseConstant => {
                Self::visit_jump_if_to_boolean_false_constant(this);
            }
            Bytecode::JumpIfToBooleanTrue => {
                Self::visit_jump_if_to_boolean_true(this);
            }
            Bytecode::JumpIfToBooleanFalse => {
                Self::visit_jump_if_to_boolean_false(this);
            }
            Bytecode::JumpIfTrue => {
                Self::visit_jump_if_true(this);
            }
            Bytecode::JumpIfFalse => {
                Self::visit_jump_if_false(this);
            }
            Bytecode::JumpIfNull => {
                Self::visit_jump_if_null(this);
            }
            Bytecode::JumpIfNotNull => {
                Self::visit_jump_if_not_null(this);
            }
            Bytecode::JumpIfUndefined => {
                Self::visit_jump_if_undefined(this);
            }
            Bytecode::JumpIfNotUndefined => {
                Self::visit_jump_if_not_undefined(this);
            }
            Bytecode::JumpIfUndefinedOrNull => {
                Self::visit_jump_if_undefined_or_null(this);
            }
            Bytecode::JumpIfJSReceiver => {
                Self::visit_jump_if_js_receiver(this);
            }
            Bytecode::JumpIfForInDone => {
                Self::visit_jump_if_for_in_done(this);
            }
            Bytecode::SwitchOnSmiNoFeedback => {
                Self::visit_switch_on_smi_no_feedback(this);
            }
            Bytecode::ForInEnumerate => {
                Self::visit_for_in_enumerate(this);
            }
            Bytecode::ForInPrepare => {
                Self::visit_for_in_prepare(this);
            }
            Bytecode::ForInNext => {
                Self::visit_for_in_next(this);
            }
            Bytecode::ForInStep => {
                Self::visit_for_in_step(this);
            }
            Bytecode::ForOfNext => {
                Self::visit_for_of_next(this);
            }
            Bytecode::SetPendingMessage => {
                Self::visit_set_pending_message(this);
            }
            Bytecode::Throw => {
                Self::visit_throw(this);
            }
            Bytecode::ReThrow => {
                Self::visit_re_throw(this);
            }
            Bytecode::Return => {
                Self::visit_return(this);
            }
            Bytecode::ThrowReferenceErrorIfTdzHole => {
                Self::visit_throw_reference_error_if_tdz_hole(this);
            }
            Bytecode::ThrowSuperNotCalledIfTdzHole => {
                Self::visit_throw_super_not_called_if_tdz_hole(this);
            }
            Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole => {
                Self::visit_throw_super_already_called_if_not_tdz_hole(this);
            }
            Bytecode::ThrowIfNotSuperConstructor => {
                Self::visit_throw_if_not_super_constructor(this);
            }
            Bytecode::SwitchOnGeneratorState => {
                Self::visit_switch_on_generator_state(this);
            }
            Bytecode::SuspendGenerator => {
                Self::visit_suspend_generator(this);
            }
            Bytecode::ResumeGenerator => {
                Self::visit_resume_generator(this);
            }
            Bytecode::GetIterator => {
                Self::visit_get_iterator(this);
            }
            Bytecode::ArrayDestructure => {
                Self::visit_array_destructure(this);
            }
            Bytecode::Debugger => {
                Self::visit_debugger(this);
            }
            Bytecode::IncBlockCounter => {
                Self::visit_inc_block_counter(this);
            }
            Bytecode::Abort => {
                Self::visit_abort(this);
            }
            Bytecode::Star15 => {
                Self::visit_star15(this);
            }
            Bytecode::Star14 => {
                Self::visit_star14(this);
            }
            Bytecode::Star13 => {
                Self::visit_star13(this);
            }
            Bytecode::Star12 => {
                Self::visit_star12(this);
            }
            Bytecode::Star11 => {
                Self::visit_star11(this);
            }
            Bytecode::Star10 => {
                Self::visit_star10(this);
            }
            Bytecode::Star9 => {
                Self::visit_star9(this);
            }
            Bytecode::Star8 => {
                Self::visit_star8(this);
            }
            Bytecode::Star7 => {
                Self::visit_star7(this);
            }
            Bytecode::Star6 => {
                Self::visit_star6(this);
            }
            Bytecode::Star5 => {
                Self::visit_star5(this);
            }
            Bytecode::Star4 => {
                Self::visit_star4(this);
            }
            Bytecode::Star3 => {
                Self::visit_star3(this);
            }
            Bytecode::Star2 => {
                Self::visit_star2(this);
            }
            Bytecode::Star1 => {
                Self::visit_star1(this);
            }
            Bytecode::Star0 => {
                Self::visit_star0(this);
            }
            Bytecode::Illegal => {
                Self::visit_illegal(this);
            }
        }
    }

    pub unsafe fn verify_frame(this: *mut Self) {
        if FlagValues::SLOW_DEBUG_CODE.to_bool() {
            BaselineAssembler::record_comment(&raw mut (*this).basm, c" -- Verify frame size".as_ptr());
            Self::verify_frame_size(this);
            BaselineAssembler::record_comment(&raw mut (*this).basm, c" -- Verify feedback vector".as_ptr());
            {
                rt::object!(temps = ScratchRegisterScope::construct(&raw mut (*this).basm));
                let scratch = ScratchRegisterScope::acquire_scratch(temps);
                BaselineAssembler::move_operand(
                    &raw mut (*this).basm,
                    scratch,
                    BaselineAssembler::feedback_vector_operand(&raw mut (*this).basm),
                );
                let mut is_smi = Label::new();
                let mut is_ok = Label::new();
                BaselineAssembler::jump_if_smi(&raw mut (*this).basm, scratch, &raw mut is_smi, LabelDistance::Far);
                BaselineAssembler::jump_if_object_type_fast(
                    &raw mut (*this).basm,
                    Condition::Equal,
                    scratch,
                    instance_types::FEEDBACK_VECTOR_TYPE,
                    &raw mut is_ok,
                    LabelDistance::Far,
                );
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut is_smi);
                MacroAssembler::abort(
                    BaselineAssembler::masm(&raw mut (*this).basm),
                    AbortReason::ExpectedFeedbackVector,
                );
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut is_ok);
            }
            // TODO(leszeks): More verification.
        }
    }

    pub unsafe fn update_interrupt_budget_and_jump_to_label(
        this: *mut Self,
        weight: i32,
        label: *mut Label,
        skip_interrupt_label: *mut Label,
        stack_check_behavior: BaselineCompilerStackCheckBehavior,
    ) {
        if weight != 0 {
            BaselineAssembler::add_to_interrupt_budget_and_jump_if_not_exceeded(
                &raw mut (*this).basm,
                weight,
                skip_interrupt_label,
            );
            Self::call_runtime::<Operand, PushHelper<Operand>>(
                this,
                if matches!(stack_check_behavior, BaselineCompilerStackCheckBehavior::EnableStackCheck) {
                    FunctionId::BytecodeBudgetInterruptWithStackCheck_Sparkplug
                } else {
                    FunctionId::BytecodeBudgetInterrupt_Sparkplug
                },
                BaselineAssembler::function_operand(&raw mut (*this).basm),
            );
        }
        if !label.is_null() {
            BaselineAssembler::jump(&raw mut (*this).basm, label, LabelDistance::Far);
        }
    }

    pub unsafe fn jump_if_root(this: *mut Self, root: RootIndex) {
        BaselineAssembler::jump_if_root(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            root,
            Self::build_forward_jump_label(this),
            LabelDistance::Far,
        );
    }

    pub unsafe fn jump_if_not_root(this: *mut Self, root: RootIndex) {
        BaselineAssembler::jump_if_not_root(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            root,
            Self::build_forward_jump_label(this),
            LabelDistance::Far,
        );
    }

    pub unsafe fn build_forward_jump_label(this: *mut Self) -> *mut Label {
        let target_offset = BytecodeArrayIterator::get_jump_target_offset(Self::iterator(this));
        Self::ensure_label(this, target_offset, StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::from_move(false))
    }

    pub unsafe fn call_builtin_register_register(
        this: *mut Self,
        args: register_x64::Register,
        args_2: register_x64::Register,
    ) {
        move_arguments_for_builtin_register_baseline_on_stack_replacement(&raw mut (*this).basm, args, args_2);
        BaselineAssembler::call_builtin(&raw mut (*this).basm, 99);
    }

    pub unsafe fn call_builtin_u32_construct_with_spread_baseline(
        this: *mut Self,
        args: Register,
        args_2: register_x64::Register,
        args_3: u32,
        args_4: Register,
        args_5: TaggedTaggedIndex,
        args_6: RootIndex,
        args_7: RegisterList,
    ) {
        move_arguments_for_builtin_register_construct_with_spread_baseline(
            &raw mut (*this).basm,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        BaselineAssembler::call_builtin(&raw mut (*this).basm, 51);
    }

    pub unsafe fn call_builtin_shared_function_info(
        this: *mut Self,
        args: Handle<SharedFunctionInfo>,
        args_2: register_x64::Register,
    ) {
        move_arguments_for_builtin_shared_function_info(&raw mut (*this).basm, args, args_2);
        BaselineAssembler::call_builtin(&raw mut (*this).basm, 1065);
    }

    pub unsafe fn call_builtin_tagged_index_register(
        this: *mut Self,
        args: Handle<Name>,
        args_2: register_x64::Register,
        args_3: TaggedTaggedIndex,
    ) {
        move_arguments_for_builtin_baseline_assembler_register_store_global_ic_baseline(
            &raw mut (*this).basm,
            args,
            args_2,
            args_3,
        );
        BaselineAssembler::call_builtin(&raw mut (*this).basm, 472);
    }

    pub unsafe fn tail_call_builtin(this: *mut Self, args: i32, args_2: i32) {
        move_arguments_for_builtin_i32(&raw mut (*this).basm, args, args_2);
        BaselineAssembler::tail_call_builtin(&raw mut (*this).basm, 100);
    }

    pub unsafe fn call_runtime_2(this: *mut Self, function: FunctionId) {
        BaselineAssembler::load_context(&raw mut (*this).basm, CONTEXT_REGISTER);
        let nargs = BaselineAssembler::push_2(&raw mut (*this).basm);
        BaselineAssembler::call_runtime(&raw mut (*this).basm, function, nargs);
    }

    pub unsafe fn call_runtime_object_boilerplate_description(
        this: *mut Self,
        function: FunctionId,
        args: register_x64::Register,
        args_3: Handle<ObjectBoilerplateDescription>,
        args_4: register_x64::Register,
        args_5: TaggedSmi,
    ) {
        BaselineAssembler::load_context(&raw mut (*this).basm, CONTEXT_REGISTER);
        let nargs =
            BaselineAssembler::push_object_boilerplate_description(&raw mut (*this).basm, args, args_3, args_4, args_5);
        BaselineAssembler::call_runtime(&raw mut (*this).basm, function, nargs);
    }

    pub unsafe fn call_runtime_register(
        this: *mut Self,
        function: FunctionId,
        args: Register,
        args_3: Register,
        args_4: register_x64::Register,
        args_5: TaggedSmi,
        args_6: Operand,
        args_7: TaggedTaggedIndex,
    ) {
        BaselineAssembler::load_context(&raw mut (*this).basm, CONTEXT_REGISTER);
        let nargs = BaselineAssembler::push_register_register(
            &raw mut (*this).basm,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        BaselineAssembler::call_runtime(&raw mut (*this).basm, function, nargs);
    }

    /// Jumps based on calling ToBoolean on INTERPRETER_ACCUMULATOR_REGISTER.
    /// Returns into INTERPRETER_ACCUMULATOR_REGISTER
    pub unsafe fn jump_if_to_boolean(
        this: *mut Self,
        do_jump_if_true: bool,
        label: *mut Label,
        distance: LabelDistance,
    ) {
        let mut no_jump = Label::new();
        if do_jump_if_true {
            BaselineAssembler::jump_if_static_root_to_boolean(
                &raw mut (*this).basm,
                INTERPRETER_ACCUMULATOR_REGISTER,
                label,
                distance,
                &raw mut no_jump,
                LabelDistance::Near,
            );
        } else {
            BaselineAssembler::jump_if_static_root_to_boolean(
                &raw mut (*this).basm,
                INTERPRETER_ACCUMULATOR_REGISTER,
                &raw mut no_jump,
                LabelDistance::Near,
                label,
                distance,
            );
        }
        Self::call_builtin_3::<
            register_x64::Register,
            ArgumentSettingHelperToBooleanForBaselineJumpDescriptor,
            0,
            ToBooleanForBaselineJumpDescriptor,
            { ToBooleanForBaselineJumpDescriptor::NO_CONTEXT },
            1086,
        >(this, INTERPRETER_ACCUMULATOR_REGISTER);
        // ToBooleanForBaselineJump returns the ToBoolean value into return reg 1, and
        // the original value into INTERPRETER_ACCUMULATOR_REGISTER, so we don't have
        // to worry about it getting clobbered.
        BaselineAssembler::jump_if_smi_condition(
            &raw mut (*this).basm,
            if do_jump_if_true { Condition::NotEqual } else { Condition::Equal },
            RETURN_REGISTER1,
            Smi::from_int(0),
            label,
            distance,
        );
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut no_jump);
    }

    pub unsafe fn visit_lda_zero(this: *mut Self) {
        BaselineAssembler::move_smi(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, Smi::from_int(0));
    }

    pub unsafe fn visit_lda_smi(this: *mut Self) {
        let constant = Smi::from_int(BytecodeArrayIterator::get_immediate_operand(Self::iterator(this), 0));
        BaselineAssembler::move_smi(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, constant);
    }

    pub unsafe fn visit_lda_undefined(this: *mut Self) {
        BaselineAssembler::load_root(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            RootIndex::UndefinedValue,
        );
    }

    pub unsafe fn visit_lda_null(this: *mut Self) {
        BaselineAssembler::load_root(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::NullValue);
    }

    pub unsafe fn visit_lda_the_hole(this: *mut Self) {
        BaselineAssembler::load_root(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TheHoleValue);
    }

    pub unsafe fn visit_lda_tdz_hole(this: *mut Self) {
        BaselineAssembler::load_root(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TdzHoleValue);
    }

    pub unsafe fn visit_lda_true(this: *mut Self) {
        BaselineAssembler::load_root(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
    }

    pub unsafe fn visit_lda_false(this: *mut Self) {
        BaselineAssembler::load_root(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::FalseValue);
    }

    pub unsafe fn visit_lda_constant(this: *mut Self) {
        Self::load_constant(this, INTERPRETER_ACCUMULATOR_REGISTER, 0);
    }

    pub unsafe fn visit_lda_global(this: *mut Self) {
        Self::call_builtin_name::<504>(
            this,
            /* name */ Self::constant::<Name>(this, 0),
            Self::feedback_slot_as_tagged(this, 1),
        ); // slot
    }

    pub unsafe fn visit_lda_global_inside_typeof(this: *mut Self) {
        Self::call_builtin_name::<506>(
            this,
            /* name */ Self::constant::<Name>(this, 0),
            Self::feedback_slot_as_tagged(this, 1),
        ); // slot
    }

    pub unsafe fn visit_sta_global(this: *mut Self) {
        Self::call_builtin_tagged_index_register(
            this,
            /* name */ Self::constant::<Name>(this, 0),
            /* value */ INTERPRETER_ACCUMULATOR_REGISTER,
            Self::feedback_slot_as_tagged(this, 1),
        ); // slot
    }

    pub unsafe fn visit_push_context(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let context = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::load_context(&raw mut (*this).basm, context);
        BaselineAssembler::store_context(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER);
        Self::store_register(this, 0, context);
    }

    pub unsafe fn visit_pop_context(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let context = ScratchRegisterScope::acquire_scratch(scratch_scope);
        Self::load_register(this, context, 0);
        BaselineAssembler::store_context(&raw mut (*this).basm, context);
    }

    pub unsafe fn visit_lda_context_slot_no_cell(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let context = ScratchRegisterScope::acquire_scratch(scratch_scope);
        Self::load_register(this, context, 0);
        let index = Self::context_slot(this, 1);
        let depth = Self::uint(this, 2);
        BaselineAssembler::lda_context_slot_no_cell(
            &raw mut (*this).basm,
            context,
            index,
            depth,
            CompressionMode::Default,
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_lda_context_slot(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let context = ScratchRegisterScope::acquire_scratch(scratch_scope);
        let mut done = Label::new();
        Self::load_register(this, context, 0);
        let index = Self::context_slot(this, 1);
        let depth = Self::uint(this, 2);
        BaselineAssembler::lda_context_slot_no_cell(
            &raw mut (*this).basm,
            context,
            index,
            depth,
            CompressionMode::ForceDecompression,
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
        BaselineAssembler::jump_if_smi(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            &raw mut done,
            LabelDistance::Far,
        );
        BaselineAssembler::jump_if_object_type_fast(
            &raw mut (*this).basm,
            Condition::NotEqual,
            INTERPRETER_ACCUMULATOR_REGISTER,
            instance_types::CONTEXT_CELL_TYPE,
            &raw mut done,
            LabelDistance::Near,
        );
        // TODO(victorgomes): inline trivial constant value read from context cell.
        Self::call_builtin_register_3::<
            register_x64::Register,
            register_x64::Register,
            TaggedSmi,
            LoadFromContextCellDescriptor,
            { LoadFromContextCellDescriptor::NO_CONTEXT },
            1418,
        >(
            this,
            /* heap number */ INTERPRETER_ACCUMULATOR_REGISTER,
            /* context */ context,
            Smi::from_int(index as i32),
        ); // slot
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
    }

    pub unsafe fn visit_lda_immutable_context_slot(this: *mut Self) { Self::visit_lda_context_slot_no_cell(this); }

    pub unsafe fn visit_lda_current_context_slot_no_cell(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let context = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::load_context(&raw mut (*this).basm, context);
        BaselineAssembler::load_tagged_field(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            context,
            Context::offset_of_element_at(Self::context_slot(this, 0) as i32),
        );
    }

    pub unsafe fn visit_lda_current_context_slot(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let context = ScratchRegisterScope::acquire_scratch(scratch_scope);
        let mut done = Label::new();
        let index = Self::context_slot(this, 0);
        BaselineAssembler::load_context(&raw mut (*this).basm, context);
        BaselineAssembler::load_tagged_field(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            context,
            Context::offset_of_element_at(index as i32),
        );
        BaselineAssembler::jump_if_smi(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            &raw mut done,
            LabelDistance::Far,
        );
        BaselineAssembler::jump_if_object_type_fast(
            &raw mut (*this).basm,
            Condition::NotEqual,
            INTERPRETER_ACCUMULATOR_REGISTER,
            instance_types::CONTEXT_CELL_TYPE,
            &raw mut done,
            LabelDistance::Near,
        );
        // TODO(victorgomes): inline trivial constant value read from context cell.
        Self::call_builtin_register_3::<
            register_x64::Register,
            register_x64::Register,
            TaggedSmi,
            LoadFromContextCellDescriptor,
            { LoadFromContextCellDescriptor::NO_CONTEXT },
            1418,
        >(
            this,
            /* heap number */ INTERPRETER_ACCUMULATOR_REGISTER,
            /* context */ context,
            Smi::from_int(index as i32),
        ); // slot
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
    }

    pub unsafe fn visit_lda_immutable_current_context_slot(this: *mut Self) {
        Self::visit_lda_current_context_slot_no_cell(this);
    }

    pub unsafe fn visit_sta_context_slot_no_cell(this: *mut Self) {
        let value = WriteBarrierDescriptor::value_register();
        let context = WriteBarrierDescriptor::object_register();
        BaselineAssembler::move__2(&raw mut (*this).basm, value, INTERPRETER_ACCUMULATOR_REGISTER);
        Self::load_register(this, context, 0);
        let index = Self::context_slot(this, 1);
        let depth = Self::uint(this, 2);
        BaselineAssembler::sta_context_slot_no_cell(&raw mut (*this).basm, context, value, index, depth);
    }

    pub unsafe fn visit_sta_current_context_slot_no_cell(this: *mut Self) {
        let value = WriteBarrierDescriptor::value_register();
        let context = WriteBarrierDescriptor::object_register();
        BaselineAssembler::move__2(&raw mut (*this).basm, value, INTERPRETER_ACCUMULATOR_REGISTER);
        BaselineAssembler::load_context(&raw mut (*this).basm, context);
        BaselineAssembler::store_tagged_field_with_write_barrier(
            &raw mut (*this).basm,
            context,
            Context::offset_of_element_at(Self::context_slot(this, 0) as i32),
            value,
        );
    }

    pub unsafe fn visit_sta_context_slot(this: *mut Self) {
        let value = WriteBarrierDescriptor::value_register();
        let context = WriteBarrierDescriptor::object_register();
        BaselineAssembler::move__2(&raw mut (*this).basm, value, INTERPRETER_ACCUMULATOR_REGISTER);
        Self::load_register(this, context, 0);
        rt::object!(accumulator_scope = SaveAccumulatorScope::construct(this, &raw mut (*this).basm));
        Self::call_builtin_5::<
            register_x64::Register,
            register_x64::Register,
            TaggedSmi,
            TaggedTaggedIndex,
            StoreContextElementBaselineDescriptor,
            (),
            { StoreContextElementBaselineDescriptor::NO_CONTEXT },
            1420,
        >(
            this,
            /* context */ context,
            /* value */ value,
            /* slot */ Self::context_slot_as_smi(this, 1),
            Self::uint_as_tagged(this, 2),
        ); // depth
    }

    pub unsafe fn visit_sta_current_context_slot(this: *mut Self) {
        let value = WriteBarrierDescriptor::value_register();
        rt::object!(accumulator_scope = SaveAccumulatorScope::construct(this, &raw mut (*this).basm));
        BaselineAssembler::move__2(&raw mut (*this).basm, value, INTERPRETER_ACCUMULATOR_REGISTER);
        Self::call_builtin::<
            register_x64::Register,
            TaggedSmi,
            StoreCurrentContextElementBaselineDescriptor,
            { StoreCurrentContextElementBaselineDescriptor::NO_CONTEXT },
            1419,
        >(this, /* value */ value, Self::context_slot_as_smi(this, 0)); // slot
    }

    pub unsafe fn visit_lda_lookup_slot(this: *mut Self) {
        Self::call_runtime::<Handle<Name>, PushHelper<Handle<Name>>>(
            this,
            FunctionId::LoadLookupSlot,
            Self::constant::<Name>(this, 0),
        );
    }

    pub unsafe fn visit_lda_lookup_context_slot_no_cell(this: *mut Self) {
        Self::call_builtin_tagged_index_tagged_index::<495>(
            this,
            Self::constant::<Name>(this, 0),
            Self::uint_as_tagged(this, 2),
            Self::context_slot_as_tagged(this, 1),
        );
    }

    pub unsafe fn visit_lda_lookup_context_slot(this: *mut Self) {
        Self::call_builtin_tagged_index_tagged_index::<496>(
            this,
            Self::constant::<Name>(this, 0),
            Self::uint_as_tagged(this, 2),
            Self::context_slot_as_tagged(this, 1),
        );
    }

    pub unsafe fn visit_lda_lookup_global_slot(this: *mut Self) {
        Self::call_builtin_tagged_index_tagged_index::<509>(
            this,
            Self::constant::<Name>(this, 0),
            Self::uint_as_tagged(this, 2),
            Self::feedback_slot_as_tagged(this, 1),
        );
    }

    pub unsafe fn visit_lda_lookup_slot_inside_typeof(this: *mut Self) {
        Self::call_runtime::<Handle<Name>, PushHelper<Handle<Name>>>(
            this,
            FunctionId::LoadLookupSlotInsideTypeof,
            Self::constant::<Name>(this, 0),
        );
    }

    pub unsafe fn visit_lda_lookup_context_slot_no_cell_inside_typeof(this: *mut Self) {
        Self::call_builtin_tagged_index_tagged_index::<499>(
            this,
            Self::constant::<Name>(this, 0),
            Self::uint_as_tagged(this, 2),
            Self::context_slot_as_tagged(this, 1),
        );
    }

    pub unsafe fn visit_lda_lookup_context_slot_inside_typeof(this: *mut Self) {
        Self::call_builtin_tagged_index_tagged_index::<500>(
            this,
            Self::constant::<Name>(this, 0),
            Self::uint_as_tagged(this, 2),
            Self::context_slot_as_tagged(this, 1),
        );
    }

    pub unsafe fn visit_lda_lookup_global_slot_inside_typeof(this: *mut Self) {
        Self::call_builtin_tagged_index_tagged_index::<512>(
            this,
            Self::constant::<Name>(this, 0),
            Self::uint_as_tagged(this, 2),
            Self::feedback_slot_as_tagged(this, 1),
        );
    }

    pub unsafe fn visit_sta_lookup_slot(this: *mut Self) {
        let flags = Self::flag8(this, 1);
        let mut function_id = FunctionId::DebugBreakOnBytecode;
        if (flags & BitFieldLanguageMode0U8::MASK_LANGUAGE_MODE as u32) != 0 {
            function_id = FunctionId::StoreLookupSlot_Strict;
        } else if (flags & BitFieldBool1U8::MASK_BOOL as u32) != 0 {
            function_id = FunctionId::StoreLookupSlot_SloppyHoisting;
        } else {
            function_id = FunctionId::StoreLookupSlot_Sloppy;
        }
        Self::call_runtime_3::<Handle<Name>, register_x64::Register>(
            this,
            function_id,
            /* name */ Self::constant::<Name>(this, 0),
            INTERPRETER_ACCUMULATOR_REGISTER,
        ); // value
    }

    pub unsafe fn visit_ldar(this: *mut Self) { Self::load_register(this, INTERPRETER_ACCUMULATOR_REGISTER, 0); }

    pub unsafe fn visit_star(this: *mut Self) { Self::store_register(this, 0, INTERPRETER_ACCUMULATOR_REGISTER); }

    pub unsafe fn visit_star0(this: *mut Self) {
        BaselineAssembler::store_register(
            &raw mut (*this).basm,
            Register::from_short_star(Bytecode::Star0),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_star1(this: *mut Self) {
        BaselineAssembler::store_register(
            &raw mut (*this).basm,
            Register::from_short_star(Bytecode::Star1),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_star10(this: *mut Self) {
        BaselineAssembler::store_register(
            &raw mut (*this).basm,
            Register::from_short_star(Bytecode::Star10),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_star11(this: *mut Self) {
        BaselineAssembler::store_register(
            &raw mut (*this).basm,
            Register::from_short_star(Bytecode::Star11),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_star12(this: *mut Self) {
        BaselineAssembler::store_register(
            &raw mut (*this).basm,
            Register::from_short_star(Bytecode::Star12),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_star13(this: *mut Self) {
        BaselineAssembler::store_register(
            &raw mut (*this).basm,
            Register::from_short_star(Bytecode::Star13),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_star14(this: *mut Self) {
        BaselineAssembler::store_register(
            &raw mut (*this).basm,
            Register::from_short_star(Bytecode::Star14),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_star15(this: *mut Self) {
        BaselineAssembler::store_register(
            &raw mut (*this).basm,
            Register::from_short_star(Bytecode::Star15),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_star2(this: *mut Self) {
        BaselineAssembler::store_register(
            &raw mut (*this).basm,
            Register::from_short_star(Bytecode::Star2),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_star3(this: *mut Self) {
        BaselineAssembler::store_register(
            &raw mut (*this).basm,
            Register::from_short_star(Bytecode::Star3),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_star4(this: *mut Self) {
        BaselineAssembler::store_register(
            &raw mut (*this).basm,
            Register::from_short_star(Bytecode::Star4),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_star5(this: *mut Self) {
        BaselineAssembler::store_register(
            &raw mut (*this).basm,
            Register::from_short_star(Bytecode::Star5),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_star6(this: *mut Self) {
        BaselineAssembler::store_register(
            &raw mut (*this).basm,
            Register::from_short_star(Bytecode::Star6),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_star7(this: *mut Self) {
        BaselineAssembler::store_register(
            &raw mut (*this).basm,
            Register::from_short_star(Bytecode::Star7),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_star8(this: *mut Self) {
        BaselineAssembler::store_register(
            &raw mut (*this).basm,
            Register::from_short_star(Bytecode::Star8),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_star9(this: *mut Self) {
        BaselineAssembler::store_register(
            &raw mut (*this).basm,
            Register::from_short_star(Bytecode::Star9),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_mov(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let scratch = ScratchRegisterScope::acquire_scratch(scratch_scope);
        Self::load_register(this, scratch, 0);
        Self::store_register(this, 1, scratch);
    }

    pub unsafe fn visit_get_named_property(this: *mut Self) {
        if (*this).allow_sparkplug_plus {
            Self::call_builtin_tagged_index_name::<441>(
                this,
                /* object */ Self::register_operand(this, 0),
                /* name */ Self::constant::<Name>(this, 1),
                Self::feedback_slot_as_tagged(this, 2),
            ); // slot
        } else {
            Self::call_builtin_tagged_index_name::<459>(
                this,
                /* object */ Self::register_operand(this, 0),
                /* name */ Self::constant::<Name>(this, 1),
                Self::feedback_slot_as_tagged(this, 2),
            ); // slot
        }
    }

    pub unsafe fn visit_get_named_property_from_super(this: *mut Self) {
        BaselineAssembler::load_prototype(
            &raw mut (*this).basm,
            LoadWithReceiverAndVectorDescriptor::lookup_start_object_register(),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
        Self::call_builtin_5::<
            Register,
            register_x64::Register,
            Handle<Name>,
            TaggedTaggedIndex,
            LoadWithReceiverBaselineDescriptor,
            (),
            { LoadWithReceiverBaselineDescriptor::NO_CONTEXT },
            462,
        >(
            this,
            /* object */ Self::register_operand(this, 0),
            /* lookup start */ LoadWithReceiverAndVectorDescriptor::lookup_start_object_register(),
            /* name */ Self::constant::<Name>(this, 1),
            Self::feedback_slot_as_tagged(this, 2),
        ); // slot
    }

    pub unsafe fn visit_get_keyed_property(this: *mut Self) {
        Self::call_builtin_register_2::<
            Register,
            register_x64::Register,
            TaggedTaggedIndex,
            KeyedLoadBaselineDescriptor,
            { KeyedLoadBaselineDescriptor::NO_CONTEXT },
            467,
        >(
            this,
            /* object */ Self::register_operand(this, 0),
            /* key */ INTERPRETER_ACCUMULATOR_REGISTER,
            Self::feedback_slot_as_tagged(this, 1),
        ); // slot
    }

    pub unsafe fn visit_get_enumerated_keyed_property(this: *mut Self) {
        Self::call_builtin_register_4::<
            register_x64::Register,
            Register,
            Register,
            EnumeratedKeyedLoadBaselineDescriptor,
            { EnumeratedKeyedLoadBaselineDescriptor::NO_CONTEXT },
            468,
        >(
            this,
            /* object */ Self::register_operand(this, 0),
            /* key */ INTERPRETER_ACCUMULATOR_REGISTER,
            /* enum index */ Self::register_operand(this, 1),
            /* cache type */ Self::register_operand(this, 2),
            Self::feedback_slot_as_tagged(this, 3),
        ); // slot
    }

    pub unsafe fn visit_lda_module_variable(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let scratch = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::load_context(&raw mut (*this).basm, scratch);
        let cell_index = Self::int(this, 0);
        let depth = Self::uint(this, 1) as i32;
        BaselineAssembler::lda_module_variable(&raw mut (*this).basm, scratch, cell_index, depth as u32);
    }

    pub unsafe fn visit_sta_module_variable(this: *mut Self) {
        let cell_index = Self::int(this, 0);
        if cell_index < 0 {
            // Not supported (probably never).
            Self::call_runtime::<TaggedSmi, PushHelper<TaggedSmi>>(
                this,
                FunctionId::Abort,
                Smi::from_enum_abort_reason(AbortReason::UnsupportedModuleOperation),
            );
            BaselineAssembler::trap(&raw mut (*this).basm);
        }
        let value = WriteBarrierDescriptor::value_register();
        let scratch = WriteBarrierDescriptor::object_register();
        BaselineAssembler::move__2(&raw mut (*this).basm, value, INTERPRETER_ACCUMULATOR_REGISTER);
        BaselineAssembler::load_context(&raw mut (*this).basm, scratch);
        let depth = Self::uint(this, 1) as i32;
        BaselineAssembler::sta_module_variable(&raw mut (*this).basm, scratch, value, cell_index, depth as u32);
    }

    pub unsafe fn visit_get_private_field(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let context = ScratchRegisterScope::acquire_scratch(scratch_scope);
        Self::load_register(this, context, 0);
        BaselineAssembler::lda_context_slot_no_cell(
            &raw mut (*this).basm,
            context,
            Self::context_slot(this, 1),
            Self::uint(this, 2),
            CompressionMode::Default,
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
        Self::call_builtin_register_2::<
            Register,
            register_x64::Register,
            TaggedTaggedIndex,
            KeyedLoadBaselineDescriptor,
            { KeyedLoadBaselineDescriptor::NO_CONTEXT },
            467,
        >(
            this,
            /* object */ Self::register_operand(this, 3),
            /* name */ INTERPRETER_ACCUMULATOR_REGISTER,
            Self::feedback_slot_as_tagged(this, 4),
        ); // slot
    }

    pub unsafe fn visit_set_private_field(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let context = ScratchRegisterScope::acquire_scratch(scratch_scope);
        Self::load_register(this, context, 0);
        let reg = context;
        BaselineAssembler::lda_context_slot_no_cell(
            &raw mut (*this).basm,
            context,
            Self::context_slot(this, 1),
            Self::uint(this, 2),
            CompressionMode::Default,
            reg,
        );
        Self::call_builtin_5::<
            Register,
            register_x64::Register,
            register_x64::Register,
            TaggedTaggedIndex,
            StoreBaselineDescriptor,
            (),
            { StoreBaselineDescriptor::NO_CONTEXT },
            487,
        >(
            this,
            /* object */ Self::register_operand(this, 3),
            /* symbol */ reg,
            /* value */ INTERPRETER_ACCUMULATOR_REGISTER,
            Self::feedback_slot_as_tagged(this, 4),
        ); // slot
    }

    pub unsafe fn visit_set_prototype_properties(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let feedback_array = ScratchRegisterScope::acquire_scratch(scratch_scope);
        Self::load_closure_feedback_array(this, feedback_array);
        // The object upon whose prototype boilerplate shall be applied
        // ObjectBoilerplateDescription whose properties will be merged in
        // to the above object
        // Array of feedback cells. Needed to instantiate
        // ShareFunctionInfo(s) from the boilerplate
        // Index of the feedback cell of the first ShareFunctionInfo. We
        // may assume all other SFI to be tightly packed.
        Self::call_runtime_object_boilerplate_description(
            this,
            FunctionId::SetPrototypeProperties,
            INTERPRETER_ACCUMULATOR_REGISTER,
            Self::constant::<ObjectBoilerplateDescription>(this, 0),
            feedback_array,
            Self::feedback_slot_as_smi(this, 1),
        );
    }

    pub unsafe fn visit_set_named_property(this: *mut Self) {
        // StoreIC is currently a base class for multiple property store operations
        // and contains mixed logic for named and keyed, set and define operations,
        // the paths are controlled by feedback.
        // TODO(v8:12548): refactor SetNamedIC as a subclass of StoreIC, which can be
        // called here.
        Self::call_builtin_5::<
            Register,
            Handle<Name>,
            register_x64::Register,
            TaggedTaggedIndex,
            StoreBaselineDescriptor,
            (),
            { StoreBaselineDescriptor::NO_CONTEXT },
            477,
        >(
            this,
            /* object */ Self::register_operand(this, 0),
            /* name */ Self::constant::<Name>(this, 1),
            /* value */ INTERPRETER_ACCUMULATOR_REGISTER,
            Self::feedback_slot_as_tagged(this, 2),
        ); // slot
    }

    pub unsafe fn visit_define_named_own_property(this: *mut Self) {
        Self::call_builtin_5::<
            Register,
            Handle<Name>,
            register_x64::Register,
            TaggedTaggedIndex,
            StoreBaselineDescriptor,
            (),
            { StoreBaselineDescriptor::NO_CONTEXT },
            480,
        >(
            this,
            /* object */ Self::register_operand(this, 0),
            /* name */ Self::constant::<Name>(this, 1),
            /* value */ INTERPRETER_ACCUMULATOR_REGISTER,
            Self::feedback_slot_as_tagged(this, 2),
        ); // slot
    }

    pub unsafe fn visit_define_named_own_property_in_literal(this: *mut Self) {
        Self::call_builtin_5::<
            Register,
            Handle<Name>,
            register_x64::Register,
            TaggedTaggedIndex,
            StoreBaselineDescriptor,
            (),
            { StoreBaselineDescriptor::NO_CONTEXT },
            483,
        >(
            this,
            /* object */ Self::register_operand(this, 0),
            /* name */ Self::constant::<Name>(this, 1),
            /* value */ INTERPRETER_ACCUMULATOR_REGISTER,
            Self::feedback_slot_as_tagged(this, 2),
        ); // slot
    }

    pub unsafe fn visit_set_keyed_property(this: *mut Self) {
        // KeyedStoreIC is currently a base class for multiple keyed property store
        // operations and contains mixed logic for set and define operations,
        // the paths are controlled by feedback.
        // TODO(v8:12548): refactor SetKeyedIC as a subclass of KeyedStoreIC, which
        // can be called here.
        Self::call_builtin_5::<
            Register,
            Register,
            register_x64::Register,
            TaggedTaggedIndex,
            StoreBaselineDescriptor,
            (),
            { StoreBaselineDescriptor::NO_CONTEXT },
            487,
        >(
            this,
            /* object */ Self::register_operand(this, 0),
            /* key */ Self::register_operand(this, 1),
            /* value */ INTERPRETER_ACCUMULATOR_REGISTER,
            Self::feedback_slot_as_tagged(this, 2),
        ); // slot
    }

    pub unsafe fn visit_define_keyed_own_property(this: *mut Self) {
        Self::call_builtin_register_4::<
            Register,
            register_x64::Register,
            TaggedSmi,
            DefineKeyedOwnBaselineDescriptor,
            { DefineKeyedOwnBaselineDescriptor::NO_CONTEXT },
            490,
        >(
            this,
            /* object */ Self::register_operand(this, 0),
            /* key */ Self::register_operand(this, 1),
            /* value */ INTERPRETER_ACCUMULATOR_REGISTER,
            /* flags */ Self::flag8_as_smi(this, 2),
            Self::feedback_slot_as_tagged(this, 3),
        ); // slot
    }

    pub unsafe fn visit_sta_in_array_literal(this: *mut Self) {
        Self::call_builtin_5::<
            Register,
            Register,
            register_x64::Register,
            TaggedTaggedIndex,
            StoreBaselineDescriptor,
            (),
            { StoreBaselineDescriptor::NO_CONTEXT },
            492,
        >(
            this,
            /* object */ Self::register_operand(this, 0),
            /* name */ Self::register_operand(this, 1),
            /* value */ INTERPRETER_ACCUMULATOR_REGISTER,
            Self::feedback_slot_as_tagged(this, 2),
        ); // slot
    }

    pub unsafe fn visit_define_keyed_own_property_in_literal(this: *mut Self) {
        // Here we should save the accumulator, since
        // define_keyed_own_property_in_literal doesn't write the accumulator, but
        // Runtime::DefineKeyedOwnPropertyInLiteral returns the value that we got
        // from the accumulator so this still works.
        Self::call_runtime_register(
            this,
            FunctionId::DefineKeyedOwnPropertyInLiteral,
            /* object */ Self::register_operand(this, 0),
            /* name */ Self::register_operand(this, 1),
            /* value */ INTERPRETER_ACCUMULATOR_REGISTER,
            /* flags */ Self::flag8_as_smi(this, 2),
            /* feedback vector */ Self::feedback_vector(this),
            Self::feedback_slot_as_tagged(this, 3),
        ); // slot
    }

    pub unsafe fn visit_add(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitAddClosure::call(
            &VisitAddClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::register_operand(this, 0),
            INTERPRETER_ACCUMULATOR_REGISTER,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        555,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        556,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        557,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::String => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        558,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        554,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                554,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitAddClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitAddClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_add_string_constant_internalize(this: *mut Self) {
        let flags = Self::flag8(this, 2) as u8;
        let as_variant = AddStringConstantAndInternalizeVariant::add_string_constant_and_internalize_variant(flags);
        if matches!(as_variant, AddStringConstantAndInternalizeVariant::LhsIsStringConstant) {
            Self::call_builtin_u32_2::<BinaryOpBaselineDescriptor, { BinaryOpBaselineDescriptor::NO_CONTEXT }, 633>(
                this,
                Self::register_operand(this, 0),
                INTERPRETER_ACCUMULATOR_REGISTER,
                Self::feedback_slot(this, 1),
            );
        } else {
            Self::call_builtin_u32_2::<BinaryOpBaselineDescriptor, { BinaryOpBaselineDescriptor::NO_CONTEXT }, 635>(
                this,
                Self::register_operand(this, 0),
                INTERPRETER_ACCUMULATOR_REGISTER,
                Self::feedback_slot(this, 1),
            );
        }
    }

    pub unsafe fn visit_sub(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitSubClosure::call(
            &VisitSubClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::register_operand(this, 0),
            INTERPRETER_ACCUMULATOR_REGISTER,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        561,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        562,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        563,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        560,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                560,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitSubClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitSubClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_mul(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitMulClosure::call(
            &VisitMulClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::register_operand(this, 0),
            INTERPRETER_ACCUMULATOR_REGISTER,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        566,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        567,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        568,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        565,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                565,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitMulClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitMulClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_div(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitDivClosure::call(
            &VisitDivClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::register_operand(this, 0),
            INTERPRETER_ACCUMULATOR_REGISTER,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        571,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        572,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        573,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        570,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                570,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitDivClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitDivClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_mod(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitModClosure::call(
            &VisitModClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::register_operand(this, 0),
            INTERPRETER_ACCUMULATOR_REGISTER,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        576,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        577,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        578,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        575,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                575,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitModClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitModClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_exp(this: *mut Self) {
        Self::build_exponentiate::<Register, register_x64::Register, 580>(
            this,
            Self::register_operand(this, 0),
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn visit_bitwise_or(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitBitwiseOrClosure::call(
            &VisitBitwiseOrClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::register_operand(this, 0),
            INTERPRETER_ACCUMULATOR_REGISTER,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        589,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        590,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        588,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                588,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitBitwiseOrClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitBitwiseOrClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_bitwise_xor(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitBitwiseXorClosure::call(
            &VisitBitwiseXorClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::register_operand(this, 0),
            INTERPRETER_ACCUMULATOR_REGISTER,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        593,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        594,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        592,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                592,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitBitwiseXorClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitBitwiseXorClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_bitwise_and(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitBitwiseAndClosure::call(
            &VisitBitwiseAndClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::register_operand(this, 0),
            INTERPRETER_ACCUMULATOR_REGISTER,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        585,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        586,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        584,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                584,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitBitwiseAndClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitBitwiseAndClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_shift_left(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitShiftLeftClosure::call(
            &VisitShiftLeftClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::register_operand(this, 0),
            INTERPRETER_ACCUMULATOR_REGISTER,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        597,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        598,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        596,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                596,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitShiftLeftClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitShiftLeftClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_shift_right(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitShiftRightClosure::call(
            &VisitShiftRightClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::register_operand(this, 0),
            INTERPRETER_ACCUMULATOR_REGISTER,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        601,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        602,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        600,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                600,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitShiftRightClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitShiftRightClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_shift_right_logical(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitShiftRightLogicalClosure::call(
            &VisitShiftRightLogicalClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::register_operand(this, 0),
            INTERPRETER_ACCUMULATOR_REGISTER,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        605,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        606,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        604,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                604,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitShiftRightLogicalClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitShiftRightLogicalClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_add_smi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitAddSmiClosure::call(
            &VisitAddSmiClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            INTERPRETER_ACCUMULATOR_REGISTER,
            Self::int_as_smi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        555,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        556,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        557,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::String => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        558,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        608,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                register_x64::Register,
                TaggedSmi,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                608,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitAddSmiClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitAddSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        BaselineCompiler::try_emit_inline_smi_binary_operation_2::<{ Operation::Add as u8 }, 556, 608>(
            (*this).this_,
            *(*this).feedback_type,
            *(*this).feedback_index_offset,
            lhs,
            rhs,
        )
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_sub_smi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitSubSmiClosure::call(
            &VisitSubSmiClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            INTERPRETER_ACCUMULATOR_REGISTER,
            Self::int_as_smi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        561,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        562,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        563,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        609,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                register_x64::Register,
                TaggedSmi,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                609,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitSubSmiClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitSubSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        BaselineCompiler::try_emit_inline_smi_binary_operation_2::<{ Operation::Subtract as u8 }, 562, 609>(
            (*this).this_,
            *(*this).feedback_type,
            *(*this).feedback_index_offset,
            lhs,
            rhs,
        )
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_mul_smi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitMulSmiClosure::call(
            &VisitMulSmiClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            INTERPRETER_ACCUMULATOR_REGISTER,
            Self::int_as_smi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        566,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        567,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        568,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        610,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                register_x64::Register,
                TaggedSmi,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                610,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitMulSmiClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitMulSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_div_smi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitDivSmiClosure::call(
            &VisitDivSmiClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            INTERPRETER_ACCUMULATOR_REGISTER,
            Self::int_as_smi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        571,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        572,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        573,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        611,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                register_x64::Register,
                TaggedSmi,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                611,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitDivSmiClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitDivSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_mod_smi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitModSmiClosure::call(
            &VisitModSmiClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            INTERPRETER_ACCUMULATOR_REGISTER,
            Self::int_as_smi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        576,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        577,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        578,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        612,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                register_x64::Register,
                TaggedSmi,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                612,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitModSmiClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitModSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_exp_smi(this: *mut Self) {
        Self::build_exponentiate::<register_x64::Register, TaggedSmi, 613>(
            this,
            INTERPRETER_ACCUMULATOR_REGISTER,
            Self::int_as_smi(this, 0),
        );
    }

    pub unsafe fn visit_bitwise_or_smi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitBitwiseOrSmiClosure::call(
            &VisitBitwiseOrSmiClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            INTERPRETER_ACCUMULATOR_REGISTER,
            Self::int_as_smi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        589,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        590,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        615,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                register_x64::Register,
                TaggedSmi,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                615,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitBitwiseOrSmiClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitBitwiseOrSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        BaselineCompiler::try_emit_inline_smi_binary_operation::<{ Operation::BitwiseOr as u8 }, 590, 615>(
            (*this).this_,
            *(*this).feedback_type,
            *(*this).feedback_index_offset,
            lhs,
            rhs,
        )
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_bitwise_xor_smi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitBitwiseXorSmiClosure::call(
            &VisitBitwiseXorSmiClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            INTERPRETER_ACCUMULATOR_REGISTER,
            Self::int_as_smi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        593,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        594,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        616,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                register_x64::Register,
                TaggedSmi,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                616,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitBitwiseXorSmiClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitBitwiseXorSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        BaselineCompiler::try_emit_inline_smi_binary_operation::<{ Operation::BitwiseXor as u8 }, 594, 616>(
            (*this).this_,
            *(*this).feedback_type,
            *(*this).feedback_index_offset,
            lhs,
            rhs,
        )
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_bitwise_and_smi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitBitwiseAndSmiClosure::call(
            &VisitBitwiseAndSmiClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            INTERPRETER_ACCUMULATOR_REGISTER,
            Self::int_as_smi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        585,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        586,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        614,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                register_x64::Register,
                TaggedSmi,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                614,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitBitwiseAndSmiClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitBitwiseAndSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        BaselineCompiler::try_emit_inline_smi_binary_operation::<{ Operation::BitwiseAnd as u8 }, 586, 614>(
            (*this).this_,
            *(*this).feedback_type,
            *(*this).feedback_index_offset,
            lhs,
            rhs,
        )
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_shift_left_smi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitShiftLeftSmiClosure::call(
            &VisitShiftLeftSmiClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            INTERPRETER_ACCUMULATOR_REGISTER,
            Self::int_as_smi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        597,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        598,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        617,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                register_x64::Register,
                TaggedSmi,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                617,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitShiftLeftSmiClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitShiftLeftSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_shift_right_smi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitShiftRightSmiClosure::call(
            &VisitShiftRightSmiClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            INTERPRETER_ACCUMULATOR_REGISTER,
            Self::int_as_smi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        601,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        602,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        618,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                register_x64::Register,
                TaggedSmi,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                618,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitShiftRightSmiClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitShiftRightSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        BaselineCompiler::try_emit_inline_smi_binary_operation::<{ Operation::ShiftRight as u8 }, 602, 618>(
            (*this).this_,
            *(*this).feedback_type,
            *(*this).feedback_index_offset,
            lhs,
            rhs,
        )
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_shift_right_logical_smi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let mut feedback_type =
            BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
                Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
            ));
        if VisitShiftRightLogicalSmiClosure::call(
            &VisitShiftRightLogicalSmiClosure {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            INTERPRETER_ACCUMULATOR_REGISTER,
            Self::int_as_smi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        605,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        606,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        register_x64::Register,
                        TaggedSmi,
                        i32,
                        BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        619,
                    >(
                        this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                register_x64::Register,
                TaggedSmi,
                i32,
                BinaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                619,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, Self::int_as_smi(this, 0), feedback_index_offset);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitShiftRightLogicalSmiClosure {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedbackType,
    pub feedback_index_offset: *mut i32,
}

impl VisitShiftRightLogicalSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn visit_inc(this: *mut Self) {
        let feedback_index_offset = BytecodeArrayIterator::get_embedded_feedback_offset(
            Self::iterator(this),
            UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX,
        );
        let feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
            Self::embedded_feedback(this, UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if Self::try_emit_inline_smi_unary::<{ Operation::Increment as u8 }, 691, 689>(
            this,
            feedback_type,
            feedback_index_offset,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin::<
                        register_x64::Register,
                        i32,
                        UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        690,
                    >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin::<
                        register_x64::Register,
                        i32,
                        UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        691,
                    >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    Self::call_builtin::<
                        register_x64::Register,
                        i32,
                        UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        689,
                    >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            Self::call_builtin::<
                register_x64::Register,
                i32,
                UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                689,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }

    pub unsafe fn visit_dec(this: *mut Self) {
        let feedback_index_offset = BytecodeArrayIterator::get_embedded_feedback_offset(
            Self::iterator(this),
            UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX,
        );
        let feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
            Self::embedded_feedback(this, UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if Self::try_emit_inline_smi_unary::<{ Operation::Decrement as u8 }, 687, 685>(
            this,
            feedback_type,
            feedback_index_offset,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin::<
                        register_x64::Register,
                        i32,
                        UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        686,
                    >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin::<
                        register_x64::Register,
                        i32,
                        UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        687,
                    >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    Self::call_builtin::<
                        register_x64::Register,
                        i32,
                        UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        685,
                    >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            Self::call_builtin::<
                register_x64::Register,
                i32,
                UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                685,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }

    pub unsafe fn visit_negate(this: *mut Self) {
        let feedback_index_offset = BytecodeArrayIterator::get_embedded_feedback_offset(
            Self::iterator(this),
            UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX,
        );
        let feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
            Self::embedded_feedback(this, UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin::<
                        register_x64::Register,
                        i32,
                        UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        694,
                    >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin::<
                        register_x64::Register,
                        i32,
                        UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        695,
                    >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::Number => {
                    Self::call_builtin::<
                        register_x64::Register,
                        i32,
                        UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        696,
                    >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    Self::call_builtin::<
                        register_x64::Register,
                        i32,
                        UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        693,
                    >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            Self::call_builtin::<
                register_x64::Register,
                i32,
                UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                693,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }

    pub unsafe fn visit_bitwise_not(this: *mut Self) {
        let feedback_index_offset = BytecodeArrayIterator::get_embedded_feedback_offset(
            Self::iterator(this),
            UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX,
        );
        let feedback_type = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(
            Self::embedded_feedback(this, UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                BinaryOperationFeedbackType::None => {
                    Self::call_builtin::<
                        register_x64::Register,
                        i32,
                        UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        682,
                    >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                BinaryOperationFeedbackType::SignedSmall => {
                    Self::call_builtin::<
                        register_x64::Register,
                        i32,
                        UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        683,
                    >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
                _ => {
                    Self::call_builtin::<
                        register_x64::Register,
                        i32,
                        UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                        { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        681,
                    >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
                }
            }
        } else {
            Self::call_builtin::<
                register_x64::Register,
                i32,
                UnaryOpWithEmbeddedFeedbackOffsetDescriptor,
                { UnaryOpWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                681,
            >(this, INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset);
        }
    }

    pub unsafe fn visit_to_boolean_logical_not(this: *mut Self) {
        {
            rt::temp!(t, function_87);
            function_87::construct::<VisitToBooleanLogicalNotClosure>(
                t.p(),
                VisitToBooleanLogicalNotClosure { this_: this },
            );
            Self::select_boolean_constant(this, INTERPRETER_ACCUMULATOR_REGISTER, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitToBooleanLogicalNotClosure {
    pub this_: *mut BaselineCompiler,
}

impl VisitToBooleanLogicalNotClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, if_true: *mut Label, distance: LabelDistance) {
        BaselineCompiler::jump_if_to_boolean((*this).this_, false, if_true, distance);
    }
}

impl Call<*mut Label, LabelDistance> for VisitToBooleanLogicalNotClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, if_true: *mut Label, distance: LabelDistance) {
        VisitToBooleanLogicalNotClosure::call(this, if_true, distance)
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_logical_not(this: *mut Self) {
        {
            rt::temp!(t, function_87);
            function_87::construct::<VisitLogicalNotClosure>(t.p(), VisitLogicalNotClosure { this_: this });
            Self::select_boolean_constant(this, INTERPRETER_ACCUMULATOR_REGISTER, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitLogicalNotClosure {
    pub this_: *mut BaselineCompiler,
}

impl VisitLogicalNotClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, if_true: *mut Label, distance: LabelDistance) {
        BaselineAssembler::jump_if_root(
            &raw mut (*(*this).this_).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            RootIndex::FalseValue,
            if_true,
            distance,
        );
    }
}

impl Call<*mut Label, LabelDistance> for VisitLogicalNotClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, if_true: *mut Label, distance: LabelDistance) {
        VisitLogicalNotClosure::call(this, if_true, distance)
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_type_of(this: *mut Self) {
        Self::call_builtin_register_u32::<UnaryOpBaselineDescriptor, { UnaryOpBaselineDescriptor::NO_CONTEXT }, 148>(
            this,
            INTERPRETER_ACCUMULATOR_REGISTER,
            Self::feedback_slot(this, 0),
        );
    }

    pub unsafe fn visit_delete_property_strict(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let scratch = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::move__2(&raw mut (*this).basm, scratch, INTERPRETER_ACCUMULATOR_REGISTER);
        Self::call_builtin_register_3::<
            Register,
            register_x64::Register,
            TaggedSmi,
            DeletePropertyDescriptor,
            { DeletePropertyDescriptor::NO_CONTEXT },
            191,
        >(this, Self::register_operand(this, 0), scratch, Smi::from_enum_language_mode(LanguageMode::Strict));
    }

    pub unsafe fn visit_delete_property_sloppy(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let scratch = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::move__2(&raw mut (*this).basm, scratch, INTERPRETER_ACCUMULATOR_REGISTER);
        Self::call_builtin_register_3::<
            Register,
            register_x64::Register,
            TaggedSmi,
            DeletePropertyDescriptor,
            { DeletePropertyDescriptor::NO_CONTEXT },
            191,
        >(this, Self::register_operand(this, 0), scratch, Smi::from_enum_language_mode(LanguageMode::Sloppy));
    }

    pub unsafe fn visit_get_super_constructor(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let prototype = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::load_prototype(&raw mut (*this).basm, prototype, INTERPRETER_ACCUMULATOR_REGISTER);
        Self::store_register(this, 0, prototype);
    }

    pub unsafe fn visit_find_non_default_constructor_or_construct(this: *mut Self) {
        rt::object!(accumulator_scope = SaveAccumulatorScope::construct(this, &raw mut (*this).basm));
        Self::call_builtin::<Register, Register, FindNonDefaultConstructorOrConstructDescriptor, { NO_CONTEXT }, 915>(
            this,
            Self::register_operand(this, 0),
            Self::register_operand(this, 1),
        );
        Self::store_register_pair(this, 2, RETURN_REGISTER0, RETURN_REGISTER1);
    }

    pub unsafe fn visit_call_any_receiver(this: *mut Self) {
        let args = BytecodeArrayIterator::get_register_list_operand(Self::iterator(this), 1);
        let arg_count = args.register_count() as u32;
        Self::build_call::<RegisterList, PushHelperRegisterList, 27, 28>(
            this,
            Self::feedback_slot(this, 3),
            arg_count,
            args,
        );
    }

    pub unsafe fn visit_call_property(this: *mut Self) {
        let args = BytecodeArrayIterator::get_register_list_operand(Self::iterator(this), 1);
        let arg_count = args.register_count() as u32;
        Self::build_call::<RegisterList, PushHelperRegisterList, 25, 26>(
            this,
            Self::feedback_slot(this, 3),
            arg_count,
            args,
        );
    }

    pub unsafe fn visit_call_property0(this: *mut Self) {
        Self::build_call::<Register, PushHelper<Register>, 25, 26>(
            this,
            Self::feedback_slot(this, 2),
            js_parameter_count(0) as u32,
            Self::register_operand(this, 1),
        );
    }

    pub unsafe fn visit_call_property1(this: *mut Self) {
        Self::build_call_2::<Register, Register, PushHelper<Register>, 25, 26>(
            this,
            Self::feedback_slot(this, 3),
            js_parameter_count(1) as u32,
            Self::register_operand(this, 1),
            Self::register_operand(this, 2),
        );
    }

    pub unsafe fn visit_call_property2(this: *mut Self) {
        Self::build_call_register::<Register, 25, 26>(
            this,
            Self::feedback_slot(this, 4),
            js_parameter_count(2) as u32,
            Self::register_operand(this, 1),
            Self::register_operand(this, 2),
            Self::register_operand(this, 3),
        );
    }

    pub unsafe fn visit_call_undefined_receiver(this: *mut Self) {
        let args = BytecodeArrayIterator::get_register_list_operand(Self::iterator(this), 1);
        let arg_count = js_parameter_count(args.register_count()) as u32;
        Self::build_call_2::<RootIndex, RegisterList, PushHelperRegisterList, 23, 24>(
            this,
            Self::feedback_slot(this, 3),
            arg_count,
            RootIndex::UndefinedValue,
            args,
        );
    }

    pub unsafe fn visit_call_undefined_receiver0(this: *mut Self) {
        Self::build_call::<RootIndex, PushHelper<RootIndex>, 23, 24>(
            this,
            Self::feedback_slot(this, 1),
            js_parameter_count(0) as u32,
            RootIndex::UndefinedValue,
        );
    }

    pub unsafe fn visit_call_undefined_receiver1(this: *mut Self) {
        Self::build_call_2::<RootIndex, Register, PushHelper<Register>, 23, 24>(
            this,
            Self::feedback_slot(this, 2),
            js_parameter_count(1) as u32,
            RootIndex::UndefinedValue,
            Self::register_operand(this, 1),
        );
    }

    pub unsafe fn visit_call_undefined_receiver2(this: *mut Self) {
        Self::build_call_register::<RootIndex, 23, 24>(
            this,
            Self::feedback_slot(this, 3),
            js_parameter_count(2) as u32,
            RootIndex::UndefinedValue,
            Self::register_operand(this, 1),
            Self::register_operand(this, 2),
        );
    }

    pub unsafe fn visit_call_with_spread(this: *mut Self) {
        let mut args = BytecodeArrayIterator::get_register_list_operand(Self::iterator(this), 1);
        // Do not push the spread argument
        let spread_register = args.last_register();
        args = RegisterList::truncate(&raw mut args, args.register_count().wrapping_sub(1));
        let arg_count = args.register_count() as u32;
        Self::call_builtin_register::<
            Register,
            u32,
            RegisterList,
            CallWithSpreadBaselineDescriptor,
            (),
            { CallWithSpreadBaselineDescriptor::NO_CONTEXT },
            35,
        >(
            this,
            /* kFunction */ Self::register_operand(this, 0),
            /* ActualArgumentsCount */ arg_count,
            /* Spread */ spread_register,
            /* kSlot */ Self::feedback_slot(this, 3),
            args,
        );
    }

    pub unsafe fn visit_call_runtime(this: *mut Self) {
        Self::call_runtime::<RegisterList, PushHelperRegisterList>(
            this,
            BytecodeArrayIterator::get_runtime_id_operand(Self::iterator(this), 0),
            BytecodeArrayIterator::get_register_list_operand(Self::iterator(this), 1),
        );
    }

    pub unsafe fn visit_call_runtime_for_pair(this: *mut Self) {
        let builtin = BytecodeArrayIterator::get_runtime_id_operand(Self::iterator(this), 0);
        match builtin {
            FunctionId::LoadLookupSlotForCall => {
                // TODO(olivf) Once we have more builtins to support here we should find
                // out how to do this generically.
                let in_ = BytecodeArrayIterator::get_register_list_operand(Self::iterator(this), 1);
                let out = BytecodeArrayIterator::get_register_pair_operand(Self::iterator(this), 3);
                rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
                let out_reg = ScratchRegisterScope::acquire_scratch(scratch_scope);
                BaselineAssembler::register_frame_address(&raw mut (*this).basm, out.first, out_reg);
                Self::call_runtime_3::<Register, register_x64::Register>(
                    this,
                    FunctionId::LoadLookupSlotForCall_Baseline,
                    in_.first_register(),
                    out_reg,
                );
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn visit_call_js_runtime(this: *mut Self) {
        let args = BytecodeArrayIterator::get_register_list_operand(Self::iterator(this), 1);
        let arg_count = js_parameter_count(args.register_count()) as u32;
        // Load context for load_native_context_slot.
        BaselineAssembler::load_context(&raw mut (*this).basm, CONTEXT_REGISTER);
        BaselineAssembler::load_native_context_slot(
            &raw mut (*this).basm,
            JAVA_SCRIPT_CALL_TARGET_REGISTER,
            BytecodeArrayIterator::get_native_context_index_operand(Self::iterator(this), 0),
        );
        Self::call_builtin_5::<
            register_x64::Register,
            u32,
            RootIndex,
            RegisterList,
            CallTrampolineDescriptor,
            (),
            { NO_CONTEXT },
            20,
        >(
            this,
            /* kFunction */ JAVA_SCRIPT_CALL_TARGET_REGISTER,
            /* ActualArgumentsCount */ arg_count,
            /* kReceiver */ RootIndex::UndefinedValue,
            args,
        );
    }

    pub unsafe fn visit_invoke_intrinsic(this: *mut Self) {
        let intrinsic_id = BytecodeArrayIterator::get_intrinsic_id_operand(Self::iterator(this), 0);
        let args = BytecodeArrayIterator::get_register_list_operand(Self::iterator(this), 1);
        match intrinsic_id {
            FunctionId::InlineAsyncFunctionAwait => {
                Self::visit_intrinsic_async_function_await(this, args);
            }
            FunctionId::InlineAsyncFunctionEnter => {
                Self::visit_intrinsic_async_function_enter(this, args);
            }
            FunctionId::InlineAsyncFunctionReject => {
                Self::visit_intrinsic_async_function_reject(this, args);
            }
            FunctionId::InlineAsyncFunctionResolve => {
                Self::visit_intrinsic_async_function_resolve(this, args);
            }
            FunctionId::InlineAsyncGeneratorAwait => {
                Self::visit_intrinsic_async_generator_await(this, args);
            }
            FunctionId::InlineAsyncGeneratorReject => {
                Self::visit_intrinsic_async_generator_reject(this, args);
            }
            FunctionId::InlineAsyncGeneratorResolve => {
                Self::visit_intrinsic_async_generator_resolve(this, args);
            }
            FunctionId::InlineAsyncGeneratorYieldWithAwait => {
                Self::visit_intrinsic_async_generator_yield_with_await(this, args);
            }
            FunctionId::InlineCreateJSGeneratorObject => {
                Self::visit_intrinsic_create_js_generator_object(this, args);
            }
            FunctionId::InlineGeneratorGetResumeMode => {
                Self::visit_intrinsic_generator_get_resume_mode(this, args);
            }
            FunctionId::InlineGeneratorClose => {
                Self::visit_intrinsic_generator_close(this, args);
            }
            FunctionId::InlineGetImportMetaObject => {
                Self::visit_intrinsic_get_import_meta_object(this, args);
            }
            FunctionId::InlineCopyDataProperties => {
                Self::visit_intrinsic_copy_data_properties(this, args);
            }
            FunctionId::InlineCopyDataPropertiesWithExcludedPropertiesOnStack => {
                Self::visit_intrinsic_copy_data_properties_with_excluded_properties_on_stack(this, args);
            }
            FunctionId::InlineCreateIterResultObject => {
                Self::visit_intrinsic_create_iter_result_object(this, args);
            }
            FunctionId::InlineGeneratorYieldResult => {
                Self::visit_intrinsic_generator_yield_result(this, args);
            }
            FunctionId::InlineCreateAsyncFromSyncIterator => {
                Self::visit_intrinsic_create_async_from_sync_iterator(this, args);
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn visit_intrinsic_copy_data_properties(this: *mut Self, args: RegisterList) {
        Self::call_builtin_3::<
            RegisterList,
            ArgumentSettingHelper0<CopyDataPropertiesDescriptor>,
            { CopyDataPropertiesDescriptor::MAX_REGISTER_PARAMS },
            CopyDataPropertiesDescriptor,
            { CopyDataPropertiesDescriptor::NO_CONTEXT },
            192,
        >(this, args);
    }

    pub unsafe fn visit_intrinsic_copy_data_properties_with_excluded_properties_on_stack(
        this: *mut Self,
        args: RegisterList,
    ) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let rscratch = ScratchRegisterScope::acquire_scratch(scratch_scope);
        // Use an offset from args[0] instead of args[1] to pass a valid "end of"
        // pointer in the case where args.register_count() == 1.
        BaselineAssembler::register_frame_address(
            &raw mut (*this).basm,
            Register::new(args.index(0).index().wrapping_add(1)),
            rscratch,
        );
        Self::call_builtin_register_2::<
            Register,
            i32,
            register_x64::Register,
            CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor,
            { NO_CONTEXT },
            197,
        >(this, args.index(0), args.register_count().wrapping_sub(1), rscratch);
    }

    pub unsafe fn visit_intrinsic_create_iter_result_object(this: *mut Self, args: RegisterList) {
        Self::call_builtin_3::<
            RegisterList,
            ArgumentSettingHelper0<CreateIterResultObjectDescriptor>,
            { CreateIterResultObjectDescriptor::MAX_REGISTER_PARAMS },
            CreateIterResultObjectDescriptor,
            { CreateIterResultObjectDescriptor::NO_CONTEXT },
            409,
        >(this, args);
    }

    pub unsafe fn visit_intrinsic_create_async_from_sync_iterator(this: *mut Self, args: RegisterList) {
        Self::call_builtin_3::<
            Register,
            ArgumentSettingHelperCreateAsyncFromSyncIteratorBaselineDescriptor,
            0,
            CreateAsyncFromSyncIteratorBaselineDescriptor,
            { CreateAsyncFromSyncIteratorBaselineDescriptor::NO_CONTEXT },
            1133,
        >(this, args.index(0));
    }

    pub unsafe fn visit_intrinsic_create_js_generator_object(this: *mut Self, args: RegisterList) {
        Self::call_builtin_3::<
            RegisterList,
            ArgumentSettingHelper0<CreateGeneratorObjectDescriptor>,
            { CreateGeneratorObjectDescriptor::MAX_REGISTER_PARAMS },
            CreateGeneratorObjectDescriptor,
            { CreateGeneratorObjectDescriptor::NO_CONTEXT },
            410,
        >(this, args);
    }

    pub unsafe fn visit_intrinsic_generator_get_resume_mode(this: *mut Self, args: RegisterList) {
        BaselineAssembler::load_register(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, args.index(0));
        BaselineAssembler::load_tagged_field(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            INTERPRETER_ACCUMULATOR_REGISTER,
            offset_of!(JSGeneratorObject, resume_mode) as i32,
        );
    }

    pub unsafe fn visit_intrinsic_generator_close(this: *mut Self, args: RegisterList) {
        BaselineAssembler::load_register(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, args.index(0));
        BaselineAssembler::store_tagged_signed_field(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            offset_of!(JSGeneratorObject, continuation) as i32,
            Smi::from_int(JSGeneratorObject::GENERATOR_CLOSED),
        );
        BaselineAssembler::load_root(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            RootIndex::UndefinedValue,
        );
    }

    pub unsafe fn visit_intrinsic_get_import_meta_object(this: *mut Self, args: RegisterList) {
        Self::call_builtin_2::<
            GetImportMetaObjectBaselineDescriptor,
            { GetImportMetaObjectBaselineDescriptor::NO_CONTEXT },
            1130,
        >(this);
    }

    pub unsafe fn visit_intrinsic_async_function_await(this: *mut Self, args: RegisterList) {
        Self::call_builtin_3::<
            RegisterList,
            ArgumentSettingHelper0<AsyncFunctionAwaitDescriptor>,
            { AsyncFunctionAwaitDescriptor::MAX_REGISTER_PARAMS },
            AsyncFunctionAwaitDescriptor,
            { AsyncFunctionAwaitDescriptor::NO_CONTEXT },
            275,
        >(this, args);
    }

    pub unsafe fn visit_intrinsic_async_function_enter(this: *mut Self, args: RegisterList) {
        Self::call_builtin_3::<
            RegisterList,
            ArgumentSettingHelper0<AsyncFunctionEnterDescriptor>,
            { AsyncFunctionEnterDescriptor::MAX_REGISTER_PARAMS },
            AsyncFunctionEnterDescriptor,
            { AsyncFunctionEnterDescriptor::NO_CONTEXT },
            271,
        >(this, args);
    }

    pub unsafe fn visit_intrinsic_async_function_reject(this: *mut Self, args: RegisterList) {
        Self::call_builtin_3::<
            RegisterList,
            ArgumentSettingHelper0<AsyncFunctionRejectDescriptor>,
            { AsyncFunctionRejectDescriptor::MAX_REGISTER_PARAMS },
            AsyncFunctionRejectDescriptor,
            { AsyncFunctionRejectDescriptor::NO_CONTEXT },
            272,
        >(this, args);
    }

    pub unsafe fn visit_intrinsic_async_function_resolve(this: *mut Self, args: RegisterList) {
        Self::call_builtin_3::<
            RegisterList,
            ArgumentSettingHelper0<AsyncFunctionResolveDescriptor>,
            { AsyncFunctionResolveDescriptor::MAX_REGISTER_PARAMS },
            AsyncFunctionResolveDescriptor,
            { AsyncFunctionResolveDescriptor::NO_CONTEXT },
            273,
        >(this, args);
    }

    pub unsafe fn visit_intrinsic_generator_yield_result(this: *mut Self, args: RegisterList) {
        let generator = WriteBarrierDescriptor::object_register();
        let mut allocate = Label::new();
        let mut done = Label::new();
        BaselineAssembler::load_register(&raw mut (*this).basm, generator, args.index(1)); // generator
        // Check whether the caller asked to skip result allocation
        // (resume_mode == NextTrySkipAlloc).
        BaselineAssembler::load_tagged_field(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            generator,
            offset_of!(JSGeneratorObject, resume_mode) as i32,
        );
        BaselineAssembler::jump_if_smi_condition(
            &raw mut (*this).basm,
            Condition::NotEqual,
            INTERPRETER_ACCUMULATOR_REGISTER,
            Smi::from_int(ResumeMode::NextTrySkipAlloc as i32),
            &raw mut allocate,
            LabelDistance::Far,
        );
        // Skip allocation: ack handshake and return bare value.
        BaselineAssembler::store_tagged_signed_field(
            &raw mut (*this).basm,
            generator,
            offset_of!(JSGeneratorObject, resume_mode) as i32,
            Smi::from_int(ResumeMode::NextAllocSkipped as i32),
        );
        BaselineAssembler::load_register(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, args.index(0)); // value
        BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Far);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut allocate);
        Self::call_builtin::<
            Register,
            RootIndex,
            CreateIterResultObjectDescriptor,
            { CreateIterResultObjectDescriptor::NO_CONTEXT },
            409,
        >(this, args.index(0), RootIndex::FalseValue);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
    }

    pub unsafe fn visit_intrinsic_async_generator_await(this: *mut Self, args: RegisterList) {
        Self::call_builtin_3::<
            RegisterList,
            ArgumentSettingHelper0<AsyncGeneratorAwaitDescriptor>,
            { AsyncGeneratorAwaitDescriptor::MAX_REGISTER_PARAMS },
            AsyncGeneratorAwaitDescriptor,
            { AsyncGeneratorAwaitDescriptor::NO_CONTEXT },
            887,
        >(this, args);
    }

    pub unsafe fn visit_intrinsic_async_generator_reject(this: *mut Self, args: RegisterList) {
        Self::call_builtin_3::<
            RegisterList,
            ArgumentSettingHelper0<AsyncGeneratorRejectDescriptor>,
            { AsyncGeneratorRejectDescriptor::MAX_REGISTER_PARAMS },
            AsyncGeneratorRejectDescriptor,
            { AsyncGeneratorRejectDescriptor::NO_CONTEXT },
            879,
        >(this, args);
    }

    pub unsafe fn visit_intrinsic_async_generator_resolve(this: *mut Self, args: RegisterList) {
        Self::call_builtin_3::<
            RegisterList,
            ArgumentSettingHelper0<AsyncGeneratorResolveDescriptor>,
            { AsyncGeneratorResolveDescriptor::MAX_REGISTER_PARAMS },
            AsyncGeneratorResolveDescriptor,
            { AsyncGeneratorResolveDescriptor::NO_CONTEXT },
            878,
        >(this, args);
    }

    pub unsafe fn visit_intrinsic_async_generator_yield_with_await(this: *mut Self, args: RegisterList) {
        Self::call_builtin_3::<
            RegisterList,
            ArgumentSettingHelper0<AsyncGeneratorYieldWithAwaitDescriptor>,
            { AsyncGeneratorYieldWithAwaitDescriptor::MAX_REGISTER_PARAMS },
            AsyncGeneratorYieldWithAwaitDescriptor,
            { AsyncGeneratorYieldWithAwaitDescriptor::NO_CONTEXT },
            880,
        >(this, args);
    }

    pub unsafe fn visit_construct(this: *mut Self) {
        let args = BytecodeArrayIterator::get_register_list_operand(Self::iterator(this), 1);
        let arg_count = js_parameter_count(args.register_count()) as u32;
        Self::call_builtin_4::<
            Register,
            register_x64::Register,
            u32,
            u32,
            RootIndex,
            RegisterList,
            ConstructBaselineDescriptor,
            0,
            0,
            { ConstructBaselineDescriptor::NO_CONTEXT },
            59,
        >(
            this,
            /* kFunction */ Self::register_operand(this, 0),
            /* NewTarget */ INTERPRETER_ACCUMULATOR_REGISTER,
            /* ActualArgumentsCount */ arg_count,
            /* kSlot */ Self::feedback_slot(this, 3),
            /* kReceiver */ RootIndex::UndefinedValue,
            args,
        );
    }

    pub unsafe fn visit_construct_with_spread(this: *mut Self) {
        let mut args = BytecodeArrayIterator::get_register_list_operand(Self::iterator(this), 1);
        // Do not push the spread argument
        let spread_register = args.last_register();
        args = RegisterList::truncate(&raw mut args, args.register_count().wrapping_sub(1));
        let arg_count = js_parameter_count(args.register_count()) as u32;
        let new_target = StaticCallInterfaceDescriptor::<ConstructWithSpreadBaselineDescriptor>::get_register_parameter(
            ConstructWithSpreadBaselineDescriptorParameterIndices::NewTarget as i32,
        );
        BaselineAssembler::move__2(&raw mut (*this).basm, new_target, INTERPRETER_ACCUMULATOR_REGISTER);
        Self::call_builtin_u32_construct_with_spread_baseline(
            this,
            /* kFunction */ Self::register_operand(this, 0),
            /* NewTarget */ new_target,
            /* ActualArgumentsCount */ arg_count,
            /* Spread */ spread_register,
            /* kSlot */ Self::feedback_slot_as_tagged(this, 3),
            /* kReceiver */ RootIndex::UndefinedValue,
            args,
        );
    }

    pub unsafe fn visit_construct_forward_all_args(this: *mut Self) {
        let new_target =
            StaticCallInterfaceDescriptor::<ConstructForwardAllArgsBaselineDescriptor>::get_register_parameter(
                ConstructForwardAllArgsBaselineDescriptorParameterIndices::NewTarget as i32,
            );
        BaselineAssembler::move__2(&raw mut (*this).basm, new_target, INTERPRETER_ACCUMULATOR_REGISTER);
        Self::call_builtin_register_3::<
            Register,
            register_x64::Register,
            TaggedTaggedIndex,
            ConstructForwardAllArgsBaselineDescriptor,
            { NO_CONTEXT },
            56,
        >(
            this,
            /* kFunction */ Self::register_operand(this, 0),
            /* NewTarget */ new_target,
            Self::feedback_slot_as_tagged(this, 1),
        ); // kSlot
    }

    pub unsafe fn get_compare_branch_candidate(this: *mut Self) -> optional<CompareBranchCandidate> {
        if FlagValues::SLOW_DEBUG_CODE.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut next_iterator = rt::room!(BytecodeArrayIterator);
        BytecodeArrayIterator::clone(&raw mut next_iterator, Self::iterator(this), no_gc);
        let _next_iterator = rt::guard(&raw mut next_iterator);
        BytecodeArrayIterator::advance(&raw mut next_iterator);
        match BytecodeArrayIterator::current_bytecode(&raw const next_iterator) {
            Bytecode::JumpIfTrue | Bytecode::JumpIfTrueConstant => {
                optional::<CompareBranchCandidate>::from_v(CompareBranchCandidate {
                    true_offset: BytecodeArrayIterator::get_jump_target_offset(&raw const next_iterator),
                    false_offset: BytecodeArrayIterator::next_offset(&raw const next_iterator),
                })
            }
            Bytecode::JumpIfFalse | Bytecode::JumpIfFalseConstant => {
                optional::<CompareBranchCandidate>::from_v(CompareBranchCandidate {
                    true_offset: BytecodeArrayIterator::next_offset(&raw const next_iterator),
                    false_offset: BytecodeArrayIterator::get_jump_target_offset(&raw const next_iterator),
                })
            }
            _ => optional::<CompareBranchCandidate>::from_nullopt_t(NULLOPT),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompilerTryEmitInlineSmiCompareClosure_2<
    const OPERATION: u8,
    const SMI_BUILTIN: i32,
    const GENERIC_BUILTIN: i32,
> {
    pub this_: *mut BaselineCompiler,
    pub lhs: *mut register_x64::Register,
    pub slow: *mut Label,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompilerTryEmitInlineSmiCompareClosure<
    const OPERATION: u8,
    const SMI_BUILTIN: i32,
    const GENERIC_BUILTIN: i32,
> {
    pub this_: *mut BaselineCompiler,
    pub lhs: *mut register_x64::Register,
}

impl<const OPERATION: u8, const SMI_BUILTIN: i32, const GENERIC_BUILTIN: i32>
    BaselineCompilerTryEmitInlineSmiCompareClosure_2<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>
{
    #[inline]
    pub unsafe fn call(this: *const Self, true_target: *mut Label, distance: LabelDistance) {
        BaselineAssembler::jump_if_tagged(
            &raw mut (*(*this).this_).basm,
            Condition::Equal,
            *(*this).lhs,
            INTERPRETER_ACCUMULATOR_REGISTER,
            true_target,
            distance,
        );
        // Neither path writes the boolean result before this check, so the
        // accumulator still holds the rhs on the path to `slow`.
        BaselineAssembler::jump_if_not_smi(
            &raw mut (*(*this).this_).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            (*this).slow,
            LabelDistance::Near,
        );
    }
}

impl<const OPERATION: u8, const SMI_BUILTIN: i32, const GENERIC_BUILTIN: i32>
    BaselineCompilerTryEmitInlineSmiCompareClosure<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>
{
    #[inline]
    pub unsafe fn call<const N: i32>(this: *const Self, true_target: *mut Label, distance: LabelDistance) {
        BaselineAssembler::jump_if_tagged(
            &raw mut (*(*this).this_).basm,
            Condition::condition(N),
            *(*this).lhs,
            INTERPRETER_ACCUMULATOR_REGISTER,
            true_target,
            distance,
        );
    }

    #[inline]
    pub unsafe fn call_2<const N: i32>(this: *const Self, true_target: *mut Label, distance: LabelDistance) {
        BaselineAssembler::jump_if_tagged(
            &raw mut (*(*this).this_).basm,
            Condition::condition(N),
            INTERPRETER_ACCUMULATOR_REGISTER,
            *(*this).lhs,
            true_target,
            distance,
        );
    }
}

pub type BaselineCompilerTryEmitInlineSmiCompareClosureEqual =
    BaselineCompilerTryEmitInlineSmiCompareClosure_2<{ Operation::Equal as u8 }, 642, 636>;

pub type BaselineCompilerTryEmitInlineSmiCompareClosureStrictEqual =
    BaselineCompilerTryEmitInlineSmiCompareClosure_2<{ Operation::StrictEqual as u8 }, 652, 645>;

pub type BaselineCompilerTryEmitInlineSmiCompareClosureLessThanOrEqual =
    BaselineCompilerTryEmitInlineSmiCompareClosure<{ Operation::LessThanOrEqual as u8 }, 668, 657>;

pub type BaselineCompilerTryEmitInlineSmiCompareClosureLessThan =
    BaselineCompilerTryEmitInlineSmiCompareClosure<{ Operation::LessThan as u8 }, 660, 655>;

pub type BaselineCompilerTryEmitInlineSmiCompareClosureGreaterThanOrEqual =
    BaselineCompilerTryEmitInlineSmiCompareClosure<{ Operation::GreaterThanOrEqual as u8 }, 672, 658>;

pub type BaselineCompilerTryEmitInlineSmiCompareClosureGreaterThan =
    BaselineCompilerTryEmitInlineSmiCompareClosure<{ Operation::GreaterThan as u8 }, 664, 656>;

impl<const OPERATION: u8, const SMI_BUILTIN: i32, const GENERIC_BUILTIN: i32> Call<*mut Label, LabelDistance>
    for BaselineCompilerTryEmitInlineSmiCompareClosure_2<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, true_target: *mut Label, distance: LabelDistance) {
        BaselineCompilerTryEmitInlineSmiCompareClosure_2::<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>::call(
            this,
            true_target,
            distance,
        )
    }
}

impl Call<*mut Label, LabelDistance> for BaselineCompilerTryEmitInlineSmiCompareClosureLessThanOrEqual {
    #[inline(always)]
    unsafe fn call(this: *const Self, true_target: *mut Label, distance: LabelDistance) {
        BaselineCompilerTryEmitInlineSmiCompareClosureLessThanOrEqual::call::<{ Condition::LessThanEqual as i32 }>(
            this,
            true_target,
            distance,
        )
    }
}

impl Call<*mut Label, LabelDistance> for BaselineCompilerTryEmitInlineSmiCompareClosureLessThan {
    #[inline(always)]
    unsafe fn call(this: *const Self, true_target: *mut Label, distance: LabelDistance) {
        BaselineCompilerTryEmitInlineSmiCompareClosureLessThan::call::<{ Condition::LessThan as i32 }>(
            this,
            true_target,
            distance,
        )
    }
}

impl Call<*mut Label, LabelDistance> for BaselineCompilerTryEmitInlineSmiCompareClosureGreaterThanOrEqual {
    #[inline(always)]
    unsafe fn call(this: *const Self, true_target: *mut Label, distance: LabelDistance) {
        BaselineCompilerTryEmitInlineSmiCompareClosureGreaterThanOrEqual::call_2::<{ Condition::LessThanEqual as i32 }>(
            this,
            true_target,
            distance,
        )
    }
}

impl Call<*mut Label, LabelDistance> for BaselineCompilerTryEmitInlineSmiCompareClosureGreaterThan {
    #[inline(always)]
    unsafe fn call(this: *const Self, true_target: *mut Label, distance: LabelDistance) {
        BaselineCompilerTryEmitInlineSmiCompareClosureGreaterThan::call_2::<{ Condition::LessThan as i32 }>(
            this,
            true_target,
            distance,
        )
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_test_equal(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let feedback_type = CompareOperationFeedback::decode_type_index(CompareOperationFeedbackTypeIndex::type_index(
            Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if Self::try_emit_inline_smi_compare_2::<{ Operation::Equal as u8 }, 642, 636>(
            this,
            feedback_type,
            feedback_index_offset,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                CompareOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        643,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        642,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        638,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::InternalizedString => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        640,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::String => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        639,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::Receiver => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        641,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::Any => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        637,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        636,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                CompareWithEmbeddedFeedbackOffsetDescriptor,
                { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                636,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }

    pub unsafe fn visit_test_equal_strict(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let feedback_type = CompareOperationFeedback::decode_type_index(CompareOperationFeedbackTypeIndex::type_index(
            Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if Self::try_emit_inline_smi_compare_2::<{ Operation::StrictEqual as u8 }, 652, 645>(
            this,
            feedback_type,
            feedback_index_offset,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                CompareOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        653,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        652,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        648,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::InternalizedString => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        651,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::String => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        650,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::Receiver => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        649,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::Any => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        646,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::Symbol => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        647,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        645,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                CompareWithEmbeddedFeedbackOffsetDescriptor,
                { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                645,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }

    pub unsafe fn visit_test_less_than(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let feedback_type = CompareOperationFeedback::decode_type_index(CompareOperationFeedbackTypeIndex::type_index(
            Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if Self::try_emit_inline_smi_compare::<{ Operation::LessThan as u8 }, 660, 655>(
            this,
            feedback_type,
            feedback_index_offset,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                CompareOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        661,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        660,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        659,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        655,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                CompareWithEmbeddedFeedbackOffsetDescriptor,
                { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                655,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }

    pub unsafe fn visit_test_greater_than(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let feedback_type = CompareOperationFeedback::decode_type_index(CompareOperationFeedbackTypeIndex::type_index(
            Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if Self::try_emit_inline_smi_compare::<{ Operation::GreaterThan as u8 }, 664, 656>(
            this,
            feedback_type,
            feedback_index_offset,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                CompareOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        665,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        664,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        663,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        656,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                CompareWithEmbeddedFeedbackOffsetDescriptor,
                { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                656,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }

    pub unsafe fn visit_test_less_than_or_equal(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let feedback_type = CompareOperationFeedback::decode_type_index(CompareOperationFeedbackTypeIndex::type_index(
            Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if Self::try_emit_inline_smi_compare::<{ Operation::LessThanOrEqual as u8 }, 668, 657>(
            this,
            feedback_type,
            feedback_index_offset,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                CompareOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        669,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        668,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        667,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        657,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                CompareWithEmbeddedFeedbackOffsetDescriptor,
                { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                657,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }

    pub unsafe fn visit_test_greater_than_or_equal(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::get_embedded_feedback_offset(Self::iterator(this), EMBEDDED_FEEDBACK_OPERAND_INDEX);
        let feedback_type = CompareOperationFeedback::decode_type_index(CompareOperationFeedbackTypeIndex::type_index(
            Self::embedded_feedback(this, EMBEDDED_FEEDBACK_OPERAND_INDEX),
        ));
        if Self::try_emit_inline_smi_compare::<{ Operation::GreaterThanOrEqual as u8 }, 672, 658>(
            this,
            feedback_type,
            feedback_index_offset,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus {
            match feedback_type {
                CompareOperationFeedbackType::None => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        673,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::SignedSmall => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        672,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                CompareOperationFeedbackType::Number => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        671,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
                _ => {
                    Self::call_builtin_register_2::<
                        Register,
                        register_x64::Register,
                        i32,
                        CompareWithEmbeddedFeedbackOffsetDescriptor,
                        { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                        658,
                    >(
                        this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
                    );
                }
            }
        } else {
            Self::call_builtin_register_2::<
                Register,
                register_x64::Register,
                i32,
                CompareWithEmbeddedFeedbackOffsetDescriptor,
                { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
                658,
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
    }

    pub unsafe fn visit_test_reference_equal(this: *mut Self) {
        {
            rt::temp!(t, function_87);
            function_87::construct::<VisitTestReferenceEqualClosure>(
                t.p(),
                VisitTestReferenceEqualClosure { this_: this },
            );
            Self::select_boolean_constant(this, INTERPRETER_ACCUMULATOR_REGISTER, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitTestReferenceEqualClosure {
    pub this_: *mut BaselineCompiler,
}

impl VisitTestReferenceEqualClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, is_true: *mut Label, distance: LabelDistance) {
        BaselineAssembler::jump_if_tagged_operand_operand(
            &raw mut (*(*this).this_).basm,
            Condition::Equal,
            BaselineAssembler::register_frame_operand(BaselineCompiler::register_operand((*this).this_, 0)),
            INTERPRETER_ACCUMULATOR_REGISTER,
            is_true,
            distance,
        );
    }
}

impl Call<*mut Label, LabelDistance> for VisitTestReferenceEqualClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, is_true: *mut Label, distance: LabelDistance) {
        VisitTestReferenceEqualClosure::call(this, is_true, distance)
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_test_instance_of(this: *mut Self) {
        let callable = StaticCallInterfaceDescriptor::<CompareBaselineDescriptor>::get_register_parameter_i32_3(
            CompareBaselineDescriptorParameterIndices::Right as i32,
        );
        BaselineAssembler::move__2(&raw mut (*this).basm, callable, INTERPRETER_ACCUMULATOR_REGISTER);
        Self::call_builtin_u32_2::<CompareBaselineDescriptor, { CompareBaselineDescriptor::NO_CONTEXT }, 732>(
            this,
            /* object */ Self::register_operand(this, 0),
            /* callable */ callable,
            Self::feedback_slot(this, 1),
        ); // slot
    }

    pub unsafe fn visit_test_in(this: *mut Self) {
        Self::call_builtin_register_2::<
            register_x64::Register,
            Register,
            TaggedTaggedIndex,
            KeyedHasICBaselineDescriptor,
            { KeyedHasICBaselineDescriptor::NO_CONTEXT },
            517,
        >(
            this,
            /* object */ INTERPRETER_ACCUMULATOR_REGISTER,
            /* name */ Self::register_operand(this, 0),
            Self::feedback_slot_as_tagged(this, 1),
        ); // slot
    }

    pub unsafe fn visit_test_undetectable(this: *mut Self) {
        let mut done = Label::new();
        let mut is_smi = Label::new();
        let mut not_undetectable = Label::new();
        BaselineAssembler::jump_if_smi(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            &raw mut is_smi,
            LabelDistance::Near,
        );
        let map_bit_field = INTERPRETER_ACCUMULATOR_REGISTER;
        BaselineAssembler::load_map(&raw mut (*this).basm, map_bit_field, INTERPRETER_ACCUMULATOR_REGISTER);
        BaselineAssembler::load_word8_field(
            &raw mut (*this).basm,
            map_bit_field,
            map_bit_field,
            offset_of!(Map, bit_field) as i32,
        );
        BaselineAssembler::test_and_branch(
            &raw mut (*this).basm,
            map_bit_field,
            BitFieldBool1U8::MASK_BOOL as i32,
            Condition::Zero,
            &raw mut not_undetectable,
            LabelDistance::Near,
        );
        BaselineAssembler::load_root(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
        BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Near);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut is_smi);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut not_undetectable);
        BaselineAssembler::load_root(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::FalseValue);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
    }

    pub unsafe fn visit_test_null(this: *mut Self) {
        {
            rt::temp!(t, function_87);
            function_87::construct::<VisitTestNullClosure>(t.p(), VisitTestNullClosure { this_: this });
            Self::select_boolean_constant(this, INTERPRETER_ACCUMULATOR_REGISTER, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitTestNullClosure {
    pub this_: *mut BaselineCompiler,
}

impl VisitTestNullClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, is_true: *mut Label, distance: LabelDistance) {
        BaselineAssembler::jump_if_root(
            &raw mut (*(*this).this_).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            RootIndex::NullValue,
            is_true,
            distance,
        );
    }
}

impl Call<*mut Label, LabelDistance> for VisitTestNullClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, is_true: *mut Label, distance: LabelDistance) {
        VisitTestNullClosure::call(this, is_true, distance)
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_test_undefined(this: *mut Self) {
        {
            rt::temp!(t, function_87);
            function_87::construct::<VisitTestUndefinedClosure>(t.p(), VisitTestUndefinedClosure { this_: this });
            Self::select_boolean_constant(this, INTERPRETER_ACCUMULATOR_REGISTER, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitTestUndefinedClosure {
    pub this_: *mut BaselineCompiler,
}

impl VisitTestUndefinedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, is_true: *mut Label, distance: LabelDistance) {
        BaselineAssembler::jump_if_root(
            &raw mut (*(*this).this_).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            RootIndex::UndefinedValue,
            is_true,
            distance,
        );
    }
}

impl Call<*mut Label, LabelDistance> for VisitTestUndefinedClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, is_true: *mut Label, distance: LabelDistance) {
        VisitTestUndefinedClosure::call(this, is_true, distance)
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_test_type_of(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let literal_flag = LiteralFlag::literal_flag(Self::flag8(this, 0) as u8);
        let mut done = Label::new();
        match literal_flag {
            LiteralFlag::Number => {
                let mut is_smi = Label::new();
                let mut is_heap_number = Label::new();
                BaselineAssembler::jump_if_smi(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    &raw mut is_smi,
                    LabelDistance::Near,
                );
                BaselineAssembler::jump_if_object_type_fast(
                    &raw mut (*this).basm,
                    Condition::Equal,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    instance_types::HEAP_NUMBER_TYPE,
                    &raw mut is_heap_number,
                    LabelDistance::Near,
                );
                BaselineAssembler::load_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::FalseValue,
                );
                BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Near);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut is_smi);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut is_heap_number);
                BaselineAssembler::load_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::TrueValue,
                );
            }
            LiteralFlag::String => {
                let mut is_smi = Label::new();
                let mut bad_instance_type = Label::new();
                BaselineAssembler::jump_if_smi(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    &raw mut is_smi,
                    LabelDistance::Near,
                );
                const {
                    assert!(
                        instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE as i32 == instance_types::FIRST_TYPE as i32
                    )
                };
                BaselineAssembler::jump_if_object_type(
                    &raw mut (*this).basm,
                    Condition::GreaterThanEqual,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    instance_types::FIRST_NONSTRING_TYPE,
                    ScratchRegisterScope::acquire_scratch(scratch_scope),
                    &raw mut bad_instance_type,
                    LabelDistance::Near,
                );
                BaselineAssembler::load_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::TrueValue,
                );
                BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Near);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut is_smi);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut bad_instance_type);
                BaselineAssembler::load_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::FalseValue,
                );
            }
            LiteralFlag::Symbol => {
                let mut is_smi = Label::new();
                let mut bad_instance_type = Label::new();
                BaselineAssembler::jump_if_smi(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    &raw mut is_smi,
                    LabelDistance::Near,
                );
                BaselineAssembler::jump_if_object_type_fast(
                    &raw mut (*this).basm,
                    Condition::NotEqual,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    instance_types::SYMBOL_TYPE,
                    &raw mut bad_instance_type,
                    LabelDistance::Near,
                );
                BaselineAssembler::load_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::TrueValue,
                );
                BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Near);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut is_smi);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut bad_instance_type);
                BaselineAssembler::load_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::FalseValue,
                );
            }
            LiteralFlag::Boolean => {
                let mut is_true = Label::new();
                let mut is_false = Label::new();
                BaselineAssembler::jump_if_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::TrueValue,
                    &raw mut is_true,
                    LabelDistance::Near,
                );
                BaselineAssembler::jump_if_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::FalseValue,
                    &raw mut is_false,
                    LabelDistance::Near,
                );
                BaselineAssembler::load_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::FalseValue,
                );
                BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Near);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut is_true);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut is_false);
                BaselineAssembler::load_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::TrueValue,
                );
            }
            LiteralFlag::BigInt => {
                let mut is_smi = Label::new();
                let mut bad_instance_type = Label::new();
                BaselineAssembler::jump_if_smi(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    &raw mut is_smi,
                    LabelDistance::Near,
                );
                BaselineAssembler::jump_if_object_type_fast(
                    &raw mut (*this).basm,
                    Condition::NotEqual,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    instance_types::BIGINT_TYPE,
                    &raw mut bad_instance_type,
                    LabelDistance::Near,
                );
                BaselineAssembler::load_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::TrueValue,
                );
                BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Near);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut is_smi);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut bad_instance_type);
                BaselineAssembler::load_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::FalseValue,
                );
            }
            LiteralFlag::Undefined => {
                let mut is_smi = Label::new();
                let mut is_null = Label::new();
                let mut not_undetectable = Label::new();
                BaselineAssembler::jump_if_smi(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    &raw mut is_smi,
                    LabelDistance::Near,
                );
                // null is undetectable, so test it explicitly, and return false.
                BaselineAssembler::jump_if_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::NullValue,
                    &raw mut is_null,
                    LabelDistance::Near,
                );
                // All other undetectable maps are typeof undefined.
                let map_bit_field = INTERPRETER_ACCUMULATOR_REGISTER;
                BaselineAssembler::load_map(&raw mut (*this).basm, map_bit_field, INTERPRETER_ACCUMULATOR_REGISTER);
                BaselineAssembler::load_word8_field(
                    &raw mut (*this).basm,
                    map_bit_field,
                    map_bit_field,
                    offset_of!(Map, bit_field) as i32,
                );
                BaselineAssembler::test_and_branch(
                    &raw mut (*this).basm,
                    map_bit_field,
                    BitFieldBool1U8::MASK_BOOL as i32,
                    Condition::Zero,
                    &raw mut not_undetectable,
                    LabelDistance::Near,
                );
                BaselineAssembler::load_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::TrueValue,
                );
                BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Near);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut is_smi);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut is_null);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut not_undetectable);
                BaselineAssembler::load_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::FalseValue,
                );
            }
            LiteralFlag::Function => {
                let mut is_smi = Label::new();
                let mut not_callable = Label::new();
                let mut undetectable = Label::new();
                BaselineAssembler::jump_if_smi(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    &raw mut is_smi,
                    LabelDistance::Near,
                );
                // Check if the map is callable but not undetectable.
                let map_bit_field = INTERPRETER_ACCUMULATOR_REGISTER;
                BaselineAssembler::load_map(&raw mut (*this).basm, map_bit_field, INTERPRETER_ACCUMULATOR_REGISTER);
                BaselineAssembler::load_word8_field(
                    &raw mut (*this).basm,
                    map_bit_field,
                    map_bit_field,
                    offset_of!(Map, bit_field) as i32,
                );
                BaselineAssembler::test_and_branch(
                    &raw mut (*this).basm,
                    map_bit_field,
                    BitFieldBool0U8::MASK_BOOL as i32,
                    Condition::Zero,
                    &raw mut not_callable,
                    LabelDistance::Near,
                );
                BaselineAssembler::test_and_branch(
                    &raw mut (*this).basm,
                    map_bit_field,
                    BitFieldBool1U8::MASK_BOOL as i32,
                    Condition::NotZero,
                    &raw mut undetectable,
                    LabelDistance::Near,
                );
                BaselineAssembler::load_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::TrueValue,
                );
                BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Near);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut is_smi);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut not_callable);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut undetectable);
                BaselineAssembler::load_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::FalseValue,
                );
            }
            LiteralFlag::Object => {
                let mut is_smi = Label::new();
                let mut is_null = Label::new();
                let mut bad_instance_type = Label::new();
                let mut undetectable_or_callable = Label::new();
                BaselineAssembler::jump_if_smi(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    &raw mut is_smi,
                    LabelDistance::Near,
                );
                // If the object is null, return true.
                BaselineAssembler::jump_if_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::NullValue,
                    &raw mut is_null,
                    LabelDistance::Near,
                );
                // If the object's instance type isn't within the range, return false.
                const { assert!(instance_types::LAST_JS_RECEIVER_TYPE as i32 == instance_types::LAST_TYPE as i32) };
                let map = ScratchRegisterScope::acquire_scratch(scratch_scope);
                BaselineAssembler::jump_if_object_type(
                    &raw mut (*this).basm,
                    Condition::LessThan,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    instance_types::FIRST_JS_RECEIVER_TYPE,
                    map,
                    &raw mut bad_instance_type,
                    LabelDistance::Near,
                );
                // If the map is undetectable or callable, return false.
                let map_bit_field = INTERPRETER_ACCUMULATOR_REGISTER;
                BaselineAssembler::load_word8_field(
                    &raw mut (*this).basm,
                    map_bit_field,
                    map,
                    offset_of!(Map, bit_field) as i32,
                );
                BaselineAssembler::test_and_branch(
                    &raw mut (*this).basm,
                    map_bit_field,
                    BitFieldBool1U8::MASK_BOOL as i32 | BitFieldBool0U8::MASK_BOOL as i32,
                    Condition::NotZero,
                    &raw mut undetectable_or_callable,
                    LabelDistance::Near,
                );
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut is_null);
                BaselineAssembler::load_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::TrueValue,
                );
                BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Near);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut is_smi);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut bad_instance_type);
                BaselineAssembler::bind(&raw mut (*this).basm, &raw mut undetectable_or_callable);
                BaselineAssembler::load_root(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                    RootIndex::FalseValue,
                );
            }
            LiteralFlag::Other => {
                unreachable!();
            }
        }
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
    }

    pub unsafe fn visit_to_name(this: *mut Self) {
        Self::call_builtin_3::<
            register_x64::Register,
            ArgumentSettingHelperToNameDescriptor,
            0,
            ToNameDescriptor,
            { NO_CONTEXT },
            1088,
        >(this, INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_to_number(this: *mut Self) {
        Self::call_builtin_register_u32::<
            TypeConversionBaselineDescriptor,
            { TypeConversionBaselineDescriptor::NO_CONTEXT },
            142,
        >(this, INTERPRETER_ACCUMULATOR_REGISTER, Self::feedback_slot(this, 0));
    }

    pub unsafe fn visit_to_numeric(this: *mut Self) {
        Self::call_builtin_register_u32::<
            TypeConversionBaselineDescriptor,
            { TypeConversionBaselineDescriptor::NO_CONTEXT },
            143,
        >(this, INTERPRETER_ACCUMULATOR_REGISTER, Self::feedback_slot(this, 0));
    }

    pub unsafe fn visit_to_object(this: *mut Self) {
        rt::object!(save_accumulator = SaveAccumulatorScope::construct(this, &raw mut (*this).basm));
        Self::call_builtin_3::<
            register_x64::Register,
            ArgumentSettingHelperToObjectDescriptor,
            0,
            ToObjectDescriptor,
            { NO_CONTEXT },
            1089,
        >(this, INTERPRETER_ACCUMULATOR_REGISTER);
        Self::store_register(this, 0, INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_to_string(this: *mut Self) {
        Self::call_builtin_3::<
            register_x64::Register,
            ArgumentSettingHelperToStringDescriptor,
            0,
            ToStringDescriptor,
            { NO_CONTEXT },
            1051,
        >(this, INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_to_boolean(this: *mut Self) {
        Self::call_builtin_3::<
            register_x64::Register,
            ArgumentSettingHelperToBooleanDescriptor,
            0,
            ToBooleanDescriptor,
            { ToBooleanDescriptor::NO_CONTEXT },
            1085,
        >(this, INTERPRETER_ACCUMULATOR_REGISTER);
    }

    pub unsafe fn visit_create_regexp_literal(this: *mut Self) {
        Self::call_builtin_5::<
            Operand,
            TaggedTaggedIndex,
            Handle<HeapObject>,
            TaggedSmi,
            CreateRegExpLiteralDescriptor,
            (),
            { NO_CONTEXT },
            1069,
        >(
            this,
            /* feedback vector */ Self::feedback_vector(this),
            /* slot */ Self::feedback_slot_as_tagged(this, 1),
            /* pattern */ Self::constant::<HeapObject>(this, 0),
            Self::flag16_as_smi(this, 2),
        ); // flags
    }

    pub unsafe fn visit_create_array_literal(this: *mut Self) {
        let flags = Self::flag8(this, 2);
        let flags_raw = BitFieldI32_0_5::decode_i32(flags as u8);
        if (flags & BitFieldBool5U8::MASK_BOOL as u32) != 0 {
            Self::call_builtin_5::<
                Operand,
                TaggedTaggedIndex,
                Handle<HeapObject>,
                TaggedSmi,
                CreateShallowArrayLiteralDescriptor,
                (),
                { NO_CONTEXT },
                1070,
            >(
                this,
                /* feedback vector */ Self::feedback_vector(this),
                /* slot */ Self::feedback_slot_as_tagged(this, 1),
                /* constant elements */ Self::constant::<HeapObject>(this, 0),
                Smi::from_int(flags_raw),
            ); // flags
        } else {
            Self::call_builtin_5::<
                Operand,
                TaggedTaggedIndex,
                Handle<HeapObject>,
                TaggedSmi,
                CreateArrayFromSlowBoilerplateDescriptor,
                (),
                { CreateArrayFromSlowBoilerplateDescriptor::NO_CONTEXT },
                255,
            >(
                this,
                /* feedback vector */ Self::feedback_vector(this),
                /* slot */ Self::feedback_slot_as_tagged(this, 1),
                /* constant elements */ Self::constant::<HeapObject>(this, 0),
                Smi::from_int(flags_raw),
            ); // flags
        }
    }

    pub unsafe fn visit_create_array_from_iterable(this: *mut Self) {
        Self::call_builtin_3::<
            register_x64::Register,
            ArgumentSettingHelperIterableToListWithSymbolLookupDescriptor,
            0,
            IterableToListWithSymbolLookupDescriptor,
            { IterableToListWithSymbolLookupDescriptor::NO_CONTEXT },
            525,
        >(this, INTERPRETER_ACCUMULATOR_REGISTER); // iterable
    }

    pub unsafe fn visit_create_empty_array_literal(this: *mut Self) {
        Self::call_builtin::<Operand, TaggedTaggedIndex, CreateEmptyArrayLiteralDescriptor, { NO_CONTEXT }, 1071>(
            this,
            Self::feedback_vector(this),
            Self::feedback_slot_as_tagged(this, 0),
        );
    }

    pub unsafe fn visit_create_object_literal(this: *mut Self) {
        let flags = Self::flag8(this, 2);
        let flags_raw = BitFieldI32_0_5::decode_i32(flags as u8);
        if (flags & BitFieldBool5U8::MASK_BOOL as u32) != 0 {
            Self::call_builtin_5::<
                Operand,
                TaggedTaggedIndex,
                Handle<ObjectBoilerplateDescription>,
                TaggedSmi,
                CreateShallowObjectLiteralDescriptor,
                (),
                { NO_CONTEXT },
                1072,
            >(
                this,
                /* feedback vector */ Self::feedback_vector(this),
                /* slot */ Self::feedback_slot_as_tagged(this, 1),
                /* boilerplate */ Self::constant::<ObjectBoilerplateDescription>(this, 0),
                Smi::from_int(flags_raw),
            ); // flags
        } else {
            Self::call_builtin_5::<
                Operand,
                TaggedTaggedIndex,
                Handle<ObjectBoilerplateDescription>,
                TaggedSmi,
                CreateObjectFromSlowBoilerplateDescriptor,
                (),
                { CreateObjectFromSlowBoilerplateDescriptor::NO_CONTEXT },
                256,
            >(
                this,
                /* feedback vector */ Self::feedback_vector(this),
                /* slot */ Self::feedback_slot_as_tagged(this, 1),
                /* boilerplate */ Self::constant::<ObjectBoilerplateDescription>(this, 0),
                Smi::from_int(flags_raw),
            ); // flags
        }
    }

    pub unsafe fn visit_create_empty_object_literal(this: *mut Self) {
        Self::call_builtin_2::<CreateEmptyLiteralObjectDescriptor, { NO_CONTEXT }, 1074>(this);
    }

    pub unsafe fn visit_clone_object(this: *mut Self) {
        let flags = Self::flag8(this, 1);
        let raw_flags = BitFieldI32_0_5::decode_i32(flags as u8);
        Self::call_builtin_register_3::<
            Register,
            TaggedSmi,
            TaggedTaggedIndex,
            CloneObjectBaselineDescriptor,
            { CloneObjectBaselineDescriptor::NO_CONTEXT },
            514,
        >(
            this,
            /* source */ Self::register_operand(this, 0),
            /* flags */ Smi::from_int(raw_flags),
            Self::feedback_slot_as_tagged(this, 2),
        ); // slot
    }

    pub unsafe fn visit_get_template_object(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        Self::call_builtin_5::<
            Handle<SharedFunctionInfo>,
            Handle<HeapObject>,
            u32,
            Operand,
            GetTemplateObjectDescriptor,
            (),
            { NO_CONTEXT },
            1128,
        >(
            this,
            /* shared function info */ (*this).shared_function_info,
            /* description */ Self::constant::<HeapObject>(this, 0),
            /* slot */ Self::feedback_slot(this, 1),
            Self::feedback_vector(this),
        ); // feedback_vector
    }

    pub unsafe fn visit_create_closure(this: *mut Self) {
        let feedback_cell = StaticCallInterfaceDescriptor::<FastNewClosureBaselineDescriptor>::get_register_parameter(
            FastNewClosureBaselineDescriptorParameterIndices::FeedbackCell as i32,
        );
        Self::load_closure_feedback_array(this, feedback_cell);
        BaselineAssembler::load_fixed_array_element(
            &raw mut (*this).basm,
            feedback_cell,
            feedback_cell,
            Self::feedback_slot(this, 1) as i32,
        );
        let flags = Self::flag8(this, 2);
        if BitFieldBool0U8::decode_u8::<{ BitFieldBool0U8::MASK_BOOL }>(flags as u8) {
            Self::call_builtin_shared_function_info(this, Self::constant::<SharedFunctionInfo>(this, 0), feedback_cell);
        } else {
            Self::call_runtime_3::<Handle<SharedFunctionInfo>, register_x64::Register>(
                this,
                FunctionId::NewClosure,
                Self::constant::<SharedFunctionInfo>(this, 0),
                feedback_cell,
            );
        }
    }

    pub unsafe fn visit_create_block_context(this: *mut Self) {
        Self::call_runtime::<Handle<ScopeInfo>, PushHelper<Handle<ScopeInfo>>>(
            this,
            FunctionId::PushBlockContext,
            Self::constant::<ScopeInfo>(this, 0),
        );
    }

    pub unsafe fn visit_create_catch_context(this: *mut Self) {
        Self::call_runtime_3::<Register, Handle<ScopeInfo>>(
            this,
            FunctionId::PushCatchContext,
            /* exception */ Self::register_operand(this, 0),
            Self::constant::<ScopeInfo>(this, 1),
        );
    }

    pub unsafe fn visit_create_function_context(this: *mut Self) {
        let info = Self::constant::<ScopeInfo>(this, 0);
        let slot_count = Self::uint(this, 1);
        Self::call_builtin_scope_info::<FastNewFunctionContextFunctionDescriptor, 1067>(this, info, slot_count);
    }

    pub unsafe fn visit_create_function_context_with_cells(this: *mut Self) {
        let info = Self::constant::<ScopeInfo>(this, 0);
        let slot_count = Self::uint(this, 1);
        Self::call_builtin_scope_info::<FastNewFunctionContextFunctionWithCellsDescriptor, 1068>(
            this, info, slot_count,
        );
    }

    pub unsafe fn visit_create_eval_context(this: *mut Self) {
        let info = Self::constant::<ScopeInfo>(this, 0);
        let slot_count = Self::uint(this, 1);
        if slot_count < ConstructorBuiltins::maximum_function_context_slots() as u32 {
            Self::call_builtin_scope_info::<FastNewFunctionContextEvalDescriptor, 1066>(this, info, slot_count);
        } else {
            Self::call_runtime::<Handle<ScopeInfo>, PushHelper<Handle<ScopeInfo>>>(
                this,
                FunctionId::NewFunctionContext,
                Self::constant::<ScopeInfo>(this, 0),
            );
        }
    }

    pub unsafe fn visit_create_with_context(this: *mut Self) {
        Self::call_runtime_3::<Register, Handle<ScopeInfo>>(
            this,
            FunctionId::PushWithContext,
            /* object */ Self::register_operand(this, 0),
            Self::constant::<ScopeInfo>(this, 1),
        );
    }

    pub unsafe fn visit_create_mapped_arguments(this: *mut Self) {
        if SharedFunctionInfo::has_duplicate_parameters((*this).shared_function_info.arrow().arrow()) {
            Self::call_runtime::<Operand, PushHelper<Operand>>(
                this,
                FunctionId::NewSloppyArguments,
                BaselineAssembler::function_operand(&raw mut (*this).basm),
            );
        } else {
            Self::call_builtin_3::<
                Operand,
                ArgumentSettingHelperFastNewSloppyArgumentsDescriptor,
                0,
                FastNewSloppyArgumentsDescriptor,
                { NO_CONTEXT },
                1415,
            >(this, BaselineAssembler::function_operand(&raw mut (*this).basm));
        }
    }

    pub unsafe fn visit_create_unmapped_arguments(this: *mut Self) {
        Self::call_builtin_3::<
            Operand,
            ArgumentSettingHelperFastNewStrictArgumentsDescriptor,
            0,
            FastNewStrictArgumentsDescriptor,
            { NO_CONTEXT },
            1416,
        >(this, BaselineAssembler::function_operand(&raw mut (*this).basm));
    }

    pub unsafe fn visit_create_rest_parameter(this: *mut Self) {
        Self::call_builtin_3::<
            Operand,
            ArgumentSettingHelperFastNewRestArgumentsDescriptor,
            0,
            FastNewRestArgumentsDescriptor,
            { NO_CONTEXT },
            1417,
        >(this, BaselineAssembler::function_operand(&raw mut (*this).basm));
    }

    pub unsafe fn visit_jump_loop(this: *mut Self) {
        let mut osr_armed = Label::new();
        let mut osr_not_armed = Label::new();
        let loop_depth = BytecodeArrayIterator::get_immediate_operand(Self::iterator(this), 1);
        let feedback_vector: register_x64::Register;
        let osr_state: register_x64::Register;
        {
            rt::object!(temps = ScratchRegisterScope::construct(&raw mut (*this).basm));
            feedback_vector = ScratchRegisterScope::acquire_scratch(temps);
            osr_state = ScratchRegisterScope::acquire_scratch(temps);
            Self::load_feedback_vector(this, feedback_vector);
            BaselineAssembler::load_word8_field(
                &raw mut (*this).basm,
                osr_state,
                feedback_vector,
                offset_of!(FeedbackVector, osr_state) as i32,
            );
            BaselineAssembler::jump_if_byte(
                &raw mut (*this).basm,
                Condition::UnsignedGreaterThan,
                osr_state,
                loop_depth,
                &raw mut osr_armed,
                LabelDistance::Near,
            );
        }
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut osr_not_armed);
        let label = (*this).labels.offset(BytecodeArrayIterator::get_jump_target_offset(Self::iterator(this)) as isize);
        let mut weight = BytecodeArrayIterator::get_relative_jump_target_offset(Self::iterator(this))
            .wrapping_sub(BytecodeArrayIterator::current_bytecode_size_without_prefix(Self::iterator(this)));
        // We can pass in the same label twice since it's a back edge and thus already
        // bound.
        Self::update_interrupt_budget_and_jump_to_label(
            this,
            weight,
            label,
            label,
            BaselineCompilerStackCheckBehavior::EnableStackCheck,
        );
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut osr_armed);
        let maybe_target_code = OnStackReplacementDescriptor::maybe_target_code_register();
        let mut osr = Label::new();
        {
            rt::object!(temps = ScratchRegisterScope::construct(&raw mut (*this).basm));
            let scratch0 = ScratchRegisterScope::acquire_scratch(temps);
            let scratch1 = ScratchRegisterScope::acquire_scratch(temps);
            BaselineAssembler::try_load_optimized_osr_code(
                &raw mut (*this).basm,
                maybe_target_code,
                scratch0,
                BytecodeArrayIterator::get_slot_operand(Self::iterator(this), 2),
                &raw mut osr,
                LabelDistance::Near,
            );
            BaselineAssembler::decode_field(&raw mut (*this).basm, scratch1);
            BaselineAssembler::jump_if_byte(
                &raw mut (*this).basm,
                Condition::UnsignedLessThanEqual,
                scratch1,
                loop_depth,
                &raw mut osr_not_armed,
                LabelDistance::Near,
            );
        }
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut osr);
        let mut do_osr = Label::new();
        weight =
            clamp_mul(BytecodeArray::length((*this).bytecode.arrow().arrow()), (*V8_FLAGS.p()).osr_to_tierup.value())
                .to_i32();
        BaselineAssembler::push::<register_x64::Register, PushHelper<register_x64::Register>>(
            &raw mut (*this).basm,
            maybe_target_code,
        );
        Self::update_interrupt_budget_and_jump_to_label(
            this,
            weight.wrapping_neg(),
            std::ptr::null_mut::<Label>(),
            &raw mut do_osr,
            BaselineCompilerStackCheckBehavior::DisableStackCheck,
        );
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut do_osr);
        let expected_param_count = OnStackReplacementDescriptor::expected_parameter_count_register();
        BaselineAssembler::move_smi(
            &raw mut (*this).basm,
            expected_param_count,
            Smi::from_int(BytecodeArray::parameter_count((*this).bytecode.arrow().arrow()) as i32),
        );
        BaselineAssembler::pop(&raw mut (*this).basm, maybe_target_code);
        Self::call_builtin_register_register(this, maybe_target_code, expected_param_count);
        BaselineAssembler::add_to_interrupt_budget_and_jump_if_not_exceeded(
            &raw mut (*this).basm,
            weight,
            std::ptr::null_mut::<Label>(),
        );
        BaselineAssembler::jump(&raw mut (*this).basm, &raw mut osr_not_armed, LabelDistance::Near);
    }

    pub unsafe fn visit_jump(this: *mut Self) {
        BaselineAssembler::jump(&raw mut (*this).basm, Self::build_forward_jump_label(this), LabelDistance::Far);
    }

    pub unsafe fn visit_jump_constant(this: *mut Self) { Self::visit_jump(this); }

    pub unsafe fn visit_jump_if_null_constant(this: *mut Self) { Self::visit_jump_if_null(this); }

    pub unsafe fn visit_jump_if_not_null_constant(this: *mut Self) { Self::visit_jump_if_not_null(this); }

    pub unsafe fn visit_jump_if_undefined_constant(this: *mut Self) { Self::visit_jump_if_undefined(this); }

    pub unsafe fn visit_jump_if_not_undefined_constant(this: *mut Self) { Self::visit_jump_if_not_undefined(this); }

    pub unsafe fn visit_jump_if_undefined_or_null_constant(this: *mut Self) {
        Self::visit_jump_if_undefined_or_null(this);
    }

    pub unsafe fn visit_jump_if_true_constant(this: *mut Self) { Self::visit_jump_if_true(this); }

    pub unsafe fn visit_jump_if_false_constant(this: *mut Self) { Self::visit_jump_if_false(this); }

    pub unsafe fn visit_jump_if_js_receiver_constant(this: *mut Self) { Self::visit_jump_if_js_receiver(this); }

    pub unsafe fn visit_jump_if_for_in_done_constant(this: *mut Self) { Self::visit_jump_if_for_in_done(this); }

    pub unsafe fn visit_jump_if_to_boolean_true_constant(this: *mut Self) { Self::visit_jump_if_to_boolean_true(this); }

    pub unsafe fn visit_jump_if_to_boolean_false_constant(this: *mut Self) {
        Self::visit_jump_if_to_boolean_false(this);
    }

    pub unsafe fn visit_jump_if_to_boolean_true(this: *mut Self) {
        let mut dont_jump = Label::new();
        Self::jump_if_to_boolean(this, false, &raw mut dont_jump, LabelDistance::Near);
        BaselineAssembler::jump(&raw mut (*this).basm, Self::build_forward_jump_label(this), LabelDistance::Far);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut dont_jump);
    }

    pub unsafe fn visit_jump_if_to_boolean_false(this: *mut Self) {
        let mut dont_jump = Label::new();
        Self::jump_if_to_boolean(this, true, &raw mut dont_jump, LabelDistance::Near);
        BaselineAssembler::jump(&raw mut (*this).basm, Self::build_forward_jump_label(this), LabelDistance::Far);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut dont_jump);
    }

    pub unsafe fn visit_jump_if_true(this: *mut Self) { Self::jump_if_root(this, RootIndex::TrueValue); }

    pub unsafe fn visit_jump_if_false(this: *mut Self) { Self::jump_if_root(this, RootIndex::FalseValue); }

    pub unsafe fn visit_jump_if_null(this: *mut Self) { Self::jump_if_root(this, RootIndex::NullValue); }

    pub unsafe fn visit_jump_if_not_null(this: *mut Self) { Self::jump_if_not_root(this, RootIndex::NullValue); }

    pub unsafe fn visit_jump_if_undefined(this: *mut Self) { Self::jump_if_root(this, RootIndex::UndefinedValue); }

    pub unsafe fn visit_jump_if_not_undefined(this: *mut Self) {
        Self::jump_if_not_root(this, RootIndex::UndefinedValue);
    }

    pub unsafe fn visit_jump_if_undefined_or_null(this: *mut Self) {
        let mut do_jump = Label::new();
        let mut dont_jump = Label::new();
        BaselineAssembler::jump_if_root(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            RootIndex::UndefinedValue,
            &raw mut do_jump,
            LabelDistance::Far,
        );
        BaselineAssembler::jump_if_not_root(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            RootIndex::NullValue,
            &raw mut dont_jump,
            LabelDistance::Near,
        );
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut do_jump);
        BaselineAssembler::jump(&raw mut (*this).basm, Self::build_forward_jump_label(this), LabelDistance::Far);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut dont_jump);
    }

    pub unsafe fn visit_jump_if_js_receiver(this: *mut Self) {
        let mut is_smi = Label::new();
        let mut dont_jump = Label::new();
        BaselineAssembler::jump_if_smi(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            &raw mut is_smi,
            LabelDistance::Near,
        );
        BaselineAssembler::jump_if_js_any_is_primitive(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            &raw mut dont_jump,
            LabelDistance::Near,
        );
        BaselineAssembler::jump(&raw mut (*this).basm, Self::build_forward_jump_label(this), LabelDistance::Far);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut is_smi);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut dont_jump);
    }

    pub unsafe fn visit_jump_if_for_in_done(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let index = ScratchRegisterScope::acquire_scratch(scratch_scope);
        Self::load_register(this, index, 1);
        BaselineAssembler::jump_if_tagged_operand(
            &raw mut (*this).basm,
            Condition::Equal,
            index,
            BaselineAssembler::register_frame_operand(Self::register_operand(this, 2)),
            Self::build_forward_jump_label(this),
            LabelDistance::Far,
        );
    }

    pub unsafe fn visit_switch_on_smi_no_feedback(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let offsets = BytecodeArrayIterator::get_jump_table_target_offsets(Self::iterator(this));
        if JumpTableTargetOffsets::size(&raw const offsets) == 0 {
            return;
        }
        let case_value_base =
            JumpTableTargetOffsetsIterator::deref(&mut JumpTableTargetOffsets::begin(&raw const offsets)).case_value;
        rt::scoped!(
            UniquePtrLabelPtrArray,
            labels = make_unique_with_n::<*mut Label>(JumpTableTargetOffsets::size(&raw const offsets) as usize)
        );
        let mut begin = JumpTableTargetOffsets::begin(&raw const offsets);
        let end = JumpTableTargetOffsets::end(&raw const offsets);
        while JumpTableTargetOffsetsIterator::ne(&raw mut begin, &raw const end) {
            let offset = JumpTableTargetOffsetsIterator::deref(&raw mut begin);
            *labels.index(offset.case_value.wrapping_sub(case_value_base) as usize) = Self::ensure_label(
                this,
                offset.target_offset,
                StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::from_move(false),
            );
            JumpTableTargetOffsetsIterator::inc(&raw mut begin);
        }
        let case_value = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::smi_untag(&raw mut (*this).basm, case_value, INTERPRETER_ACCUMULATOR_REGISTER);
        BaselineAssembler::switch(
            &raw mut (*this).basm,
            case_value,
            case_value_base,
            labels.get(),
            JumpTableTargetOffsets::size(&raw const offsets),
        );
    }

    pub unsafe fn visit_for_in_enumerate(this: *mut Self) {
        Self::call_builtin_3::<
            Register,
            ArgumentSettingHelperForInEnumerateDescriptor,
            0,
            ForInEnumerateDescriptor,
            { ForInEnumerateDescriptor::NO_CONTEXT },
            733,
        >(this, Self::register_operand(this, 0));
    }

    pub unsafe fn visit_for_in_prepare(this: *mut Self) {
        Self::store_register(this, 0, INTERPRETER_ACCUMULATOR_REGISTER);
        Self::call_builtin_register_3::<
            register_x64::Register,
            TaggedTaggedIndex,
            Operand,
            ForInPrepareDescriptor,
            { NO_CONTEXT },
            734,
        >(
            this, INTERPRETER_ACCUMULATOR_REGISTER, Self::feedback_slot_as_tagged(this, 1), Self::feedback_vector(this)
        );
        let first = BytecodeArrayIterator::get_register_operand(Self::iterator(this), 0);
        let second = Register::new(first.index().wrapping_add(1));
        let third = Register::new(first.index().wrapping_add(2));
        BaselineAssembler::store_register(&raw mut (*this).basm, second, RETURN_REGISTER0);
        BaselineAssembler::store_register(&raw mut (*this).basm, third, RETURN_REGISTER1);
    }

    pub unsafe fn visit_for_in_next(this: *mut Self) {
        let pair { first: cache_type, second: cache_array } =
            BytecodeArrayIterator::get_register_pair_operand(Self::iterator(this), 2);
        Self::call_builtin_4::<
            u32,
            Register,
            Register,
            Register,
            Register,
            Operand,
            ForInNextDescriptor,
            0,
            0,
            { NO_CONTEXT },
            1129,
        >(
            this,
            /* vector slot */ Self::feedback_slot(this, 3),
            /* object */ Self::register_operand(this, 0),
            /* cache array */ cache_array,
            /* cache type */ cache_type,
            /* index */ Self::register_operand(this, 1),
            Self::feedback_vector(this),
        ); // feedback vector
    }

    pub unsafe fn visit_for_in_step(this: *mut Self) {
        BaselineAssembler::increment_smi(
            &raw mut (*this).basm,
            BaselineAssembler::register_frame_operand(Self::register_operand(this, 0)),
        );
    }

    pub unsafe fn visit_set_pending_message(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let pending_message = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::move_external_reference(
            &raw mut (*this).basm,
            pending_message,
            ExternalReference::address_of_pending_message_local_isolate((*this).local_isolate),
        );
        let tmp = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::move__2(&raw mut (*this).basm, tmp, INTERPRETER_ACCUMULATOR_REGISTER);
        BaselineAssembler::move_operand(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, {
            rt::local!(v = Operand::construct(pending_message, 0));
            *v
        });
        BaselineAssembler::move_operand_operand(
            &raw mut (*this).basm,
            {
                rt::local!(v = Operand::construct(pending_message, 0));
                *v
            },
            tmp,
        );
    }

    pub unsafe fn visit_throw(this: *mut Self) {
        Self::call_runtime::<register_x64::Register, PushHelper<register_x64::Register>>(
            this,
            FunctionId::Throw,
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
        BaselineAssembler::trap(&raw mut (*this).basm);
    }

    pub unsafe fn visit_re_throw(this: *mut Self) {
        Self::call_runtime::<register_x64::Register, PushHelper<register_x64::Register>>(
            this,
            FunctionId::ReThrow,
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
        BaselineAssembler::trap(&raw mut (*this).basm);
    }

    pub unsafe fn visit_return(this: *mut Self) {
        let profiling_weight = BytecodeArrayIterator::current_offset(Self::iterator(this))
            .wrapping_add(BytecodeArrayIterator::current_bytecode_size_without_prefix(Self::iterator(this)));
        let parameter_count = BytecodeArray::parameter_count((*this).bytecode.arrow().arrow()) as i32;
        Self::tail_call_builtin(this, parameter_count, profiling_weight.wrapping_neg());
    }

    pub unsafe fn visit_throw_reference_error_if_tdz_hole(this: *mut Self) {
        let mut done = Label::new();
        BaselineAssembler::jump_if_not_root(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            RootIndex::TdzHoleValue,
            &raw mut done,
            LabelDistance::Far,
        );
        Self::call_runtime::<Handle<Name>, PushHelper<Handle<Name>>>(
            this,
            FunctionId::ThrowAccessedUninitializedVariable,
            Self::constant::<Name>(this, 0),
        );
        // Unreachable.
        BaselineAssembler::trap(&raw mut (*this).basm);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
    }

    pub unsafe fn visit_throw_super_not_called_if_tdz_hole(this: *mut Self) {
        let mut done = Label::new();
        BaselineAssembler::jump_if_not_root(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            RootIndex::TdzHoleValue,
            &raw mut done,
            LabelDistance::Far,
        );
        Self::call_runtime_2(this, FunctionId::ThrowSuperNotCalled);
        // Unreachable.
        BaselineAssembler::trap(&raw mut (*this).basm);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
    }

    pub unsafe fn visit_throw_super_already_called_if_not_tdz_hole(this: *mut Self) {
        let mut done = Label::new();
        BaselineAssembler::jump_if_root(
            &raw mut (*this).basm,
            INTERPRETER_ACCUMULATOR_REGISTER,
            RootIndex::TdzHoleValue,
            &raw mut done,
            LabelDistance::Far,
        );
        Self::call_runtime_2(this, FunctionId::ThrowSuperAlreadyCalledError);
        // Unreachable.
        BaselineAssembler::trap(&raw mut (*this).basm);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
    }

    pub unsafe fn visit_throw_if_not_super_constructor(this: *mut Self) {
        let mut done = Label::new();
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let reg = ScratchRegisterScope::acquire_scratch(scratch_scope);
        Self::load_register(this, reg, 0);
        let map_bit_field = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::load_map(&raw mut (*this).basm, map_bit_field, reg);
        BaselineAssembler::load_word8_field(
            &raw mut (*this).basm,
            map_bit_field,
            map_bit_field,
            offset_of!(Map, bit_field) as i32,
        );
        BaselineAssembler::test_and_branch(
            &raw mut (*this).basm,
            map_bit_field,
            BitFieldBool5U8::MASK_BOOL as i32,
            Condition::NotZero,
            &raw mut done,
            LabelDistance::Near,
        );
        Self::call_runtime_3::<register_x64::Register, Operand>(
            this,
            FunctionId::ThrowNotSuperConstructor,
            reg,
            BaselineAssembler::function_operand(&raw mut (*this).basm),
        );
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
    }

    pub unsafe fn visit_switch_on_generator_state(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let mut fallthrough = Label::new();
        let generator_object = ScratchRegisterScope::acquire_scratch(scratch_scope);
        Self::load_register(this, generator_object, 0);
        BaselineAssembler::jump_if_root(
            &raw mut (*this).basm,
            generator_object,
            RootIndex::UndefinedValue,
            &raw mut fallthrough,
            LabelDistance::Far,
        );
        let continuation = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::load_tagged_signed_field_and_untag(
            &raw mut (*this).basm,
            continuation,
            generator_object,
            offset_of!(JSGeneratorObject, continuation) as i32,
        );
        BaselineAssembler::store_tagged_signed_field(
            &raw mut (*this).basm,
            generator_object,
            offset_of!(JSGeneratorObject, continuation) as i32,
            Smi::from_int(JSGeneratorObject::GENERATOR_EXECUTING),
        );
        let context = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::load_tagged_field(
            &raw mut (*this).basm,
            context,
            generator_object,
            offset_of!(JSGeneratorObject, context) as i32,
        );
        BaselineAssembler::store_context(&raw mut (*this).basm, context);
        let offsets = BytecodeArrayIterator::get_jump_table_target_offsets(Self::iterator(this));
        if 0 < JumpTableTargetOffsets::size(&raw const offsets) {
            rt::scoped!(
                UniquePtrLabelPtrArray,
                labels = make_unique_with_n::<*mut Label>(JumpTableTargetOffsets::size(&raw const offsets) as usize)
            );
            let mut begin = JumpTableTargetOffsets::begin(&raw const offsets);
            let end = JumpTableTargetOffsets::end(&raw const offsets);
            while JumpTableTargetOffsetsIterator::ne(&raw mut begin, &raw const end) {
                let offset = JumpTableTargetOffsetsIterator::deref(&raw mut begin);
                *labels.index(offset.case_value as usize) = Self::ensure_label(
                    this,
                    offset.target_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::from_move(false),
                );
                JumpTableTargetOffsetsIterator::inc(&raw mut begin);
            }
            BaselineAssembler::switch(
                &raw mut (*this).basm,
                continuation,
                0,
                labels.get(),
                JumpTableTargetOffsets::size(&raw const offsets),
            );
            // We should never fall through this switch.
            // TODO(v8:11429,leszeks): Maybe remove the fallthrough check in the Switch?
            BaselineAssembler::trap(&raw mut (*this).basm);
        }
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut fallthrough);
    }

    pub unsafe fn visit_suspend_generator(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let generator_object = ScratchRegisterScope::acquire_scratch(scratch_scope);
        Self::load_register(this, generator_object, 0);
        {
            rt::object!(accumulator_scope = SaveAccumulatorScope::construct(this, &raw mut (*this).basm));
            let bytecode_offset =
                BytecodeArray::HEADER_SIZE.wrapping_add(BytecodeArrayIterator::current_offset(Self::iterator(this)));
            Self::call_builtin_5::<
                register_x64::Register,
                i32,
                i32,
                i32,
                SuspendGeneratorBaselineDescriptor,
                (),
                { SuspendGeneratorBaselineDescriptor::NO_CONTEXT },
                416,
            >(
                this,
                generator_object,
                /* suspend_id */ Self::uint(this, 3) as i32,
                bytecode_offset,
                Self::register_count(this, 2) as i32,
            ); // register_count
        }
        let parameter_count = BytecodeArray::parameter_count((*this).bytecode.arrow().arrow()) as i32;
        Self::tail_call_builtin(this, parameter_count, 0);
    }

    pub unsafe fn visit_resume_generator(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let generator_object = ScratchRegisterScope::acquire_scratch(scratch_scope);
        Self::load_register(this, generator_object, 0);
        Self::call_builtin::<
            register_x64::Register,
            i32,
            ResumeGeneratorBaselineDescriptor,
            { ResumeGeneratorBaselineDescriptor::NO_CONTEXT },
            417,
        >(this, generator_object, Self::register_count(this, 2) as i32); // register_count
    }

    pub unsafe fn visit_for_of_next(this: *mut Self) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let object = ScratchRegisterScope::acquire_scratch(scratch_scope);
        let next = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::load_register(&raw mut (*this).basm, object, Self::register_operand(this, 0));
        BaselineAssembler::load_register(&raw mut (*this).basm, next, Self::register_operand(this, 1));
        Self::call_builtin_register_3::<
            register_x64::Register,
            register_x64::Register,
            TaggedSmi,
            ForOfNextBaselineDescriptor,
            { NO_CONTEXT },
            1135,
        >(this, /* object */ object, /* next */ next, Self::feedback_slot_as_smi(this, 2)); // call_slot
    }

    pub unsafe fn visit_get_iterator(this: *mut Self) {
        Self::call_builtin_register_3::<
            Register,
            TaggedTaggedIndex,
            TaggedTaggedIndex,
            GetIteratorBaselineDescriptor,
            { GetIteratorBaselineDescriptor::NO_CONTEXT },
            1132,
        >(
            this,
            /* receiver */ Self::register_operand(this, 0),
            /* load_slot */ Self::feedback_slot_as_tagged(this, 1),
            Self::feedback_slot_as_tagged(this, 2),
        ); // call_slot
    }

    pub unsafe fn visit_array_destructure(this: *mut Self) {
        let first_reg = Self::register_operand(this, 0);
        let count = Self::register_count(this, 1);
        let first_reg_addr = StaticCallInterfaceDescriptor::<ArrayDestructureDescriptor>::get_register_parameter(2);
        BaselineAssembler::register_frame_address(&raw mut (*this).basm, first_reg, first_reg_addr);
        Self::call_builtin_register_3::<
            register_x64::Register,
            i32,
            register_x64::Register,
            ArrayDestructureDescriptor,
            { NO_CONTEXT },
            1146,
        >(this, INTERPRETER_ACCUMULATOR_REGISTER, count as i32, first_reg_addr);
    }

    pub unsafe fn visit_debugger(this: *mut Self) { Self::call_runtime_2(this, FunctionId::HandleDebuggerStatement); }

    pub unsafe fn visit_inc_block_counter(this: *mut Self) {
        rt::object!(accumulator_scope = SaveAccumulatorScope::construct(this, &raw mut (*this).basm));
        Self::call_builtin::<Operand, TaggedSmi, IncBlockCounterDescriptor, { NO_CONTEXT }, 1127>(
            this,
            BaselineAssembler::function_operand(&raw mut (*this).basm),
            Self::coverage_slot_as_smi(this, 0),
        ); // coverage array slot
    }

    pub unsafe fn visit_abort(this: *mut Self) {
        Self::call_runtime::<TaggedSmi, PushHelper<TaggedSmi>>(
            this,
            FunctionId::Abort,
            Self::abort_reason_as_smi(this, 0),
        );
        BaselineAssembler::trap(&raw mut (*this).basm);
    }

    pub unsafe fn visit_wide(this: *mut Self) {
        // Consumed by the BytecodeArrayIterator.
        unreachable!()
    }

    pub unsafe fn visit_extra_wide(this: *mut Self) {
        // Consumed by the BytecodeArrayIterator.
        unreachable!()
    }

    pub unsafe fn visit_illegal(this: *mut Self) {
        // Not emitted in valid bytecode.
        unreachable!()
    }

    pub unsafe fn visit_debug_break0(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break1(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break2(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break3(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break4(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break5(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break6(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break_extra_wide(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break_wide(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }
}

impl SaveAccumulatorScope {
    pub unsafe fn construct(this: *mut Self, compiler: *mut BaselineCompiler, assembler: *mut BaselineAssembler) {
        (*this).assembler = assembler;
        BaselineAssembler::push::<register_x64::Register, PushHelper<register_x64::Register>>(
            (*this).assembler,
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        BaselineAssembler::pop((*this).assembler, INTERPRETER_ACCUMULATOR_REGISTER);
    }
}
