// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-assembler-inl.h, src/maglev/maglev-assembler.cc, src/maglev/maglev-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::pointer_compression_is_enabled;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::UniquePtrAssemblerBuffer;
use crate::lib::optional::optional;
use crate::lib::ranges::{TransformViewArgsFromToClosure_5, transform_view};
use crate::lib::source_location::{
    EmitEagerDeoptIfNotSmiValue, EmitEagerDeoptIfSmiValue, EmitEagerDeoptIfValue, EmitEagerDeoptValue,
    JumpToDeferredIfValue, JumpToDeferredIfValue_2, JumpToDeferredIfValue_3, JumpToDeferredIfValue_4,
    SOURCE_LOCATION_IMPL_29_VALUE, SOURCE_LOCATION_IMPL_649_VALUE, SOURCE_LOCATION_IMPL_67_VALUE, source_location,
};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    TupleBuiltinStringPrototypeCharCodeOrCodePointAtMode, TupleCheckValueEqualsStringPtr,
    TupleCheckedInternalizedString, TupleFunctionEntryStackCheck, TupleI32InputI32,
    TupleI32IotaViewTransformViewArgsFromToClosure, TupleI32IotaViewTransformViewArgsNoSpreadClosure, TupleI32Register,
    TupleImpl0, TupleImpl1_2, TupleInputFeedbackVectorHandle, TupleInputI32, TupleInputMoveI32I32,
    TupleInputMoveI32Input, TupleInputMoveInput, TupleInputMoveInputI32, TupleLoadDictionaryField, TupleMapCompare,
    TupleNodePtrZoneLabelRef, TupleObjectConversion, TupleReduceInterruptBudgetForLoop,
    TupleRegisterCheckedObjectToIndex, TupleRegisterI32, TupleRegisterInt32ModulusWithOverflow,
    TupleRegisterIntPtrToNumber, TupleRegisterMaglevAssembler, TupleRegisterMapRef, TupleRegisterRefRegisterRegister,
    TupleRegisterRegister, TupleRegisterRegisterInt32ToNumber, TupleRegisterRegisterRegister,
    TupleRegisterRegisterSnapshotRegister, TupleRegisterRegisterSnapshotZoneLabelRef,
    TupleRegisterRegisterTrustedPointerTag, TupleRegisterRegisterValueIsCompressed,
    TupleRegisterRegisterValueIsCompressed_2, TupleRegisterRegisterZoneLabelRef, TupleRegisterRegisterZoneLabelRef_2,
    TupleRegisterRegister_3, TupleRegisterRegister_4, TupleRegisterSnapshotBuiltinI32,
    TupleRegisterSnapshotBuiltinRegister, TupleRegisterSnapshotRegisterBuiltinStringPrototypeCharCodeOrCodePointAtMode,
    TupleRegisterSnapshotRegisterMaglevAssembler_2, TupleRegisterSnapshotRegisterMaglevAssembler_3,
    TupleRegisterToNumberOrNumeric, TupleRegisterUint32ToNumber, TupleRegisterXMMRegister, TupleRegisterZoneLabelRef,
    TupleRegisterZoneLabelRefInt32ToNumber, TupleRegisterZoneLabelRef_2, TupleRegisterZoneLabelRef_3,
    TupleRegisterZoneLabelRef_4, TupleRegisterZoneLabelRef_5, TupleRegisterZoneLabelRef_6, TupleXMMRegister,
    TupleZoneLabelRefDeoptimizeReason, TupleZoneLabelRefLoadDictionaryField, TupleZoneLabelRefMapCompare,
    TupleZoneLabelRefNode, TupleZoneLabelRefNodeReduceInterruptBudgetType,
    TupleZoneLabelRefReduceInterruptBudgetForLoop, TupleZoneLabelRefRegister, TupleZoneLabelRefRegisterI32,
    TupleZoneLabelRefRegisterI32_2, TupleZoneLabelRefRegisterInt32DivideWithOverflow,
    TupleZoneLabelRefRegisterInt32ModulusWithOverflow, TupleZoneLabelRefRegisterRegister,
    TupleZoneLabelRefRegisterRegister_2, TupleZoneLabelRefRegisterRegister_5, TupleZoneLabelRefRegisterRegister_6,
    TupleZoneLabelRefZoneLabelRefMaglevAssembler, TupleZoneLabelRefZoneLabelRefRegister, apply_2, apply_3, apply_4,
    apply_fn_ref, apply_fn_ref_2, apply_move_3, apply_tuple, apply_tuple_2, get_0_4, get_0_5, get_0_tuple_ref_2,
    get_0_tuple_ref_6, make_tuple_14, tuple, tuple_10, tuple_2, tuple_3, tuple_4, tuple_6, tuple_9,
    tuple_cat_maglev_assembler_register, tuple_cat_maglev_assembler_tuple, tuple_cat_maglev_assembler_tuple_2,
    tuple_cat_tuple, tuple_cat_tuple_2, tuple_cat_tuple_tuple, tuple_cat_tuple_tuple_2,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{IntegerSequence0_1, IntegerSequence0_3};
use crate::lib::variant::variant_2;
use crate::lib::vector::VectorEagerDeoptInfo;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::bit_field::{BIT_FIELD_MASK_8, BitFieldBool0U8, BitFieldBool1U16, BitFieldBool1U8};
use crate::src::base::iterator::{Dec, iterator_range, make_iterator_range};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::template_utils::{
    TupleDrop, TupleForEachWithIndex, TupleForEachWithIndexImpl, TupleForEachWithIndexImpl_2, TupleForEachWithIndex_2,
    TupleForEachWithIndex_3, TupleHead, TupleSliceImpl_3, tuple_drop, tuple_drop_input, tuple_drop_input_2,
    tuple_drop_input_3, tuple_drop_move_tuple_ref, tuple_drop_move_tuple_ref_2, tuple_drop_move_tuple_ref_3,
    tuple_drop_tuple_ref, tuple_drop_tuple_ref_0, tuple_drop_tuple_ref_0_2, tuple_for_each_with_index,
    tuple_for_each_with_index_input_11, tuple_for_each_with_index_input_12, tuple_for_each_with_index_input_3,
    tuple_for_each_with_index_tuple_ref, tuple_for_each_with_index_tuple_ref_2, tuple_for_each_with_index_tuple_ref_3,
    tuple_for_each_with_index_tuple_ref_4, tuple_head, tuple_head_2, tuple_head_3_input, tuple_head_3_tuple_ref,
    tuple_head_4, tuple_head_5,
};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    AllocateDescriptor, AllocateDescriptorParameterIndices, CallApiCallbackOptimizedDescriptor,
    CallForwardVarargsDescriptor, CallInterfaceDescriptor, CallTrampolineDescriptor, CallWithSpreadDescriptor,
    ConstructWithFeedbackDescriptor, ConstructWithSpreadWithFeedbackDescriptor, CopyFastSmiOrObjectElementsDescriptor,
    DefineKeyedOwnWithVectorDescriptor, DeletePropertyDescriptor, ForInPrepareDescriptor, GrowArrayElementsDescriptor,
    LoadGlobalWithVectorDescriptor, NewHeapNumberDescriptor, NewHeapNumberDescriptorParameterIndices, Registers,
    STACK_ARGUMENT_ORDER, StackArgumentOrder, StaticCallInterfaceDescriptor, StringSubstringDescriptor,
    TrustedPointerWriteBarrierDescriptor, TypeConversionDescriptor, UnaryOpWithEmbeddedFeedbackDescriptor,
    WriteBarrierDescriptor,
};
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::macro_assembler::ComparisonMode;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::maglev_safepoint_table::{MaglevSafepointTableBuilder, MaglevSafepointTableBuilderSafepoint};
use crate::src::codegen::register::are_aliased;
use crate::src::codegen::reglist::{ALLOCATABLE_DOUBLE_REGISTERS, ALLOCATABLE_GENERAL_REGISTERS};
use crate::src::codegen::reglist_base::{RegListBase, RegListBaseIterator};
use crate::src::codegen::x64::assembler_x64::{Assembler, Condition, Operand, negate_condition};
use crate::src::codegen::x64::macro_assembler_x64::{
    DECODE_FIELD_MASK_U32_BIT_FIELD, DECODE_FIELD_MASK_U32_BIT_FIELD_BIT_FIELD_UNION, DECODE_FIELD_SHIFT_U32_BIT_FIELD,
    DECODE_FIELD_SHIFT_U32_BIT_FIELD_BIT_FIELD_UNION, MacroAssembler, field_mem_operand,
};
use crate::src::codegen::x64::register_x64::{CONTEXT_REGISTER, RETURN_REGISTER0, Register, XMMRegister};
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, DOUBLE_SIZE, OBJECT_ALIGNMENT, SYSTEM_POINTER_SIZE, SaveFPRegsMode,
    StubCallMode,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::js_operator;
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::heap_refs::{FeedbackVectorRef, JSObjectRef, MapRef, NativeContextRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::lib::tuple::{apply_fn, apply_fn_2, apply_fn_3, tuple_cat, tuple_cat_2, tuple_cat_3};
use crate::src::copies::lib::utility::{IntegerSequence0_1_2, IntegerSequence0_1_2_2};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::gen_::intl_wasm::interface_descriptors::{DetachContextCellDescriptor, ForInNextDescriptor};
use crate::src::handles::handles::Handle;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
use crate::src::maglev::maglev_ir;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_gen_state::{DeferredCodeInfo, MaglevCodeGenState, to_register};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_ir::{
    AssertCondition, BuiltinStringPrototypeCharCodeOrCodePointAtMode, CallWithSpreadArgsNoSpreadClosure,
    CheckDerivedConstructResult, CheckDerivedConstructResultGenerateCodeClosure, CheckMapsWithMigration,
    CheckMapsWithMigrationAndDeopt, CheckMapsWithMigrationAndDeoptGenerateCodeClosure,
    CheckMapsWithMigrationGenerateCodeClosure, CheckNumber, CheckType, CheckUint32IsSmi, CheckValueEqualsString,
    CheckValueEqualsStringGenerateCodeClosure, CheckedInternalizedString, CheckedInternalizedStringGenerateCodeClosure,
    CheckedObjectToIndex, CheckedObjectToIndexGenerateCodeClosure, ConstInput, ConstructWithSpreadArgsNoSpreadClosure,
    DeoptInfo, EagerDeoptInfo, ExceptionHandlerInfo, FIXED_INPUT_COUNT_3, Float64Constant, FunctionEntryStackCheck,
    FunctionEntryStackCheckGenerateCodeClosure, GenerateTransitionElementsKindClosure, HandleNoHeapWritesInterrupt,
    HandleNoHeapWritesInterruptGenerateCodeClosure, HasInPrototypeChain, HasInPrototypeChainGenerateCodeClosure,
    HoleyFloat64Constant, HoleyFloat64ToTaggedGenerateCodeClosure, Input, Int32Constant, Int32DivideWithOverflow,
    Int32ModulusWithOverflow, Int32ToNumber, Int32ToNumberGenerateCodeClosure, IntPtrConstant, IntPtrToNumber,
    IntPtrToNumberGenerateCodeClosure, LazyDeoptInfo, LoadContextSlot, LoadContextSlotGenerateCodeClosure,
    LoadDictionaryField, LoadTaggedFieldByFieldIndexGenerateCodeClosure, MaybeGrowFastElements,
    MaybeGrowFastElementsGenerateCodeClosure, MigrateMapIfNeeded, MigrateMapIfNeededGenerateCodeClosure, Node,
    NodeBase, Opcode, PolymorphicAccessInfo, ReduceInterruptBudgetForLoop, RegisterSnapshot, RootConstant,
    StoreContextSlotWithWriteBarrier, StoreContextSlotWithWriteBarrierGenerateCodeClosure, ThrowIfNotCallable,
    ThrowIfNotCallableGenerateCodeClosure, ThrowIfNotSuperConstructor, ThrowIfNotSuperConstructorGenerateCodeClosure,
    ThrowReferenceErrorIfTdzHole, ThrowReferenceErrorIfTdzHoleGenerateCodeClosure, ThrowSuperAlreadyCalledIfNotTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHoleGenerateCodeClosure, ThrowSuperNotCalledIfTdzHole,
    ThrowSuperNotCalledIfTdzHoleGenerateCodeClosure, ToFn_4, ToNumberOrNumeric, ToNumberOrNumericGenerateCodeClosure,
    TransitionElementsKind, TransitionElementsKindOrCheckMap, Uint32Constant, Uint32ToNumber,
    Uint32ToNumberGenerateCodeClosure, ValueNode, ValueRepresentation,
};
use crate::src::maglev::maglev_regalloc_node_info::RegallocValueNodeInfo;
use crate::src::maglev::x64::maglev_assembler_x64::{
    JumpIfHoleNanClosure, JumpIfUndefinedNanClosure, Move, Push, PushAllHelper, PushReverse,
    StringCharCodeOrCodePointAtClosure, StringFromCharCodeClosure, TemporaryRegisterScope,
    TemporaryRegisterScopeSavedData, TruncateDoubleToInt32Closure,
};
use crate::src::maglev::x64::maglev_ir_x64::{
    Int32DivideGenerateCodeClosure, Int32DivideWithOverflowGenerateCodeClosure,
    Int32ModulusWithOverflowGenerateCodeClosure, Int32ModulusWithOverflowGenerateCodeClosure_2,
    LoadDictionaryFieldGenerateCodeClosure, ReduceInterruptBudgetType,
};
use crate::src::numbers::conversions::double_to_smi_integer;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{ContextCell, ContextCellState, NativeContext};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{InstanceType, LAST_STRING_TYPE};
use crate::src::objects::instance_type_checker::STRING_MAP_UPPER_BOUND;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::ObjectConversion;
use crate::src::objects::oddball::{False, Oddball, Undefined};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqTwoByteString, String};
use crate::src::objects::tagged::{TaggedSmi, TaggedTaggedIndex};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::allocation::Malloced;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::offset_of;

#[inline]
pub unsafe fn space_allocation_top_address(alloc_type: AllocationType) -> IsolateFieldId {
    if matches!(alloc_type, AllocationType::Young) {
        return IsolateFieldId::NewAllocationInfoTop;
    }
    IsolateFieldId::OldAllocationInfoTop
}

#[inline]
pub unsafe fn space_allocation_limit_address(alloc_type: AllocationType) -> IsolateFieldId {
    if matches!(alloc_type, AllocationType::Young) {
        return IsolateFieldId::NewAllocationInfoLimit;
    }
    IsolateFieldId::OldAllocationInfoLimit
}

#[inline]
pub unsafe fn allocate_builtin(alloc_type: AllocationType) -> Builtin {
    if matches!(alloc_type, AllocationType::Young) {
        return builtin::AllocateInYoungGeneration;
    }
    builtin::AllocateInOldGeneration
}

/// Label allowed to be passed to deferred code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneLabelRef {
    pub label: *mut Label,
}

impl ZoneLabelRef {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { label: Zone::make::<Label>(zone, Label::new()) } }

    #[inline]
    pub unsafe fn unsafe_from_label_pointer(label: *mut Label) -> Self {
        // This is an unsafe operation, {label} must be zone allocated.
        Self::from_label(label)
    }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut Label { (*this).label }

    /// Unsafe constructor. {label} must be zone allocated.
    #[inline]
    pub unsafe fn from_label(label: *mut Label) -> Self { Self { label } }
}

/// The slot index is the offset from the frame pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackSlot {
    pub index: i32,
}

/// Helper for generating the platform-specific parts of map comparison
/// operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapCompare {
    pub masm: *mut MaglevAssembler,
    pub object: Register,
    pub map_count: usize,
    pub map: Register,
}

impl MapCompare {
    #[inline]
    pub unsafe fn get_object(this: *const Self) -> Register { (*this).object }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler {
    pub base: MacroAssembler,
    pub code_gen_state: *mut MaglevCodeGenState,
    pub scratch_register_scope: *mut TemporaryRegisterScope,
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MacroAssembler::destroy(this as *mut MacroAssembler); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MaglevAssemblerStoreMode {
    Field,
    FixedArrayElement,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ValueIsCompressed {
    ValueIsDecompressed,
    ValueIsCompressed,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ValueCanBeSmi {
    ValueCannotBeSmi,
    ValueCanBeSmi,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CharCodeMaskMode {
    ValueIsInRange,
    MustApplyMask,
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        code_gen_state: *mut MaglevCodeGenState,
    ) {
        MacroAssembler::construct_zone(
            this as *mut MacroAssembler,
            isolate,
            <variant_2<*mut Zone, *mut AccountingAllocator>>::new_2::<*mut *mut Zone>(zone),
            StrongAlias::<CodeObjectRequiredTag, bool>::from_move(false),
            UniquePtrAssemblerBuffer::new(),
        );
        *(this as *mut *const rt::Table) = &raw const MAGLEV_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
        (*this).code_gen_state = code_gen_state;
        (*this).scratch_register_scope = std::ptr::null_mut::<TemporaryRegisterScope>();
    }

    #[inline]
    pub unsafe fn get_allocatable_registers() -> RegListBase<Register> { ALLOCATABLE_GENERAL_REGISTERS }

    #[inline]
    pub unsafe fn get_allocatable_double_registers() -> RegListBase<XMMRegister> { ALLOCATABLE_DOUBLE_REGISTERS }

    #[inline]
    pub unsafe fn get_frame_pointer_offset_for_stack_slot(this: *mut Self, operand: AllocatedOperand) -> i32 {
        let mut index = operand.base.index();
        if !matches!(operand.base.representation(), MachineRepresentation::Tagged) {
            index = index.wrapping_add(MaglevCodeGenState::tagged_slots(Self::code_gen_state(this)));
        }
        Self::get_frame_pointer_offset_for_stack_slot_i32(this, index)
    }

    #[inline]
    pub unsafe fn load_bit_field<const N: i32, const M: i32, const K: i32>(
        this: *mut Self,
        result: Register,
        operand: Operand,
    ) {
        Self::load_unsigned_field(this, result, operand, N);
        MacroAssembler::decode_field::<M, K>(this as *mut MacroAssembler, result);
    }

    #[inline]
    pub unsafe fn get_deopt_label<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        reason: DeoptimizeReason,
    ) -> *mut Label {
        let deopt_info = NodeBase::eager_deopt_info(node as *mut NodeBase);
        if !matches!(EagerDeoptInfo::reason(deopt_info), DeoptimizeReason::Unknown) {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::push_eager_deopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo)
    }

    #[inline]
    pub unsafe fn emit_eager_deopt<NodeT: Copy>(this: *mut Self, node: *mut NodeT, reason: DeoptimizeReason)
    where
        NodeT: EmitEagerDeoptValue,
    {
        AssemblerBase::record_comment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"-- jump to eager deopt".as_ptr(),
                __size: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(source_location { __ptr: <NodeT as EmitEagerDeoptValue>::value().p() }),
        );
        Self::jump_to_deopt(this, Self::get_deopt_label::<NodeT>(this, node, reason));
    }

    #[inline]
    pub unsafe fn emit_eager_deopt_if<NodeT: Copy>(
        this: *mut Self,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut NodeT,
    ) where
        NodeT: EmitEagerDeoptIfValue,
    {
        AssemblerBase::record_comment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"-- Jump to eager deopt".as_ptr(),
                __size: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(source_location { __ptr: <NodeT as EmitEagerDeoptIfValue>::value().p() }),
        );
        Self::jump_if(this, cond, Self::get_deopt_label::<NodeT>(this, node, reason), LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn emit_eager_deopt_if_smi<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        object: Register,
        reason: DeoptimizeReason,
    ) where
        NodeT: EmitEagerDeoptIfSmiValue,
    {
        AssemblerBase::record_comment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"-- Jump to eager deopt".as_ptr(),
                __size: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(source_location { __ptr: <NodeT as EmitEagerDeoptIfSmiValue>::value().p() }),
        );
        Self::jump_if_smi(this, object, Self::get_deopt_label::<NodeT>(this, node, reason), LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn emit_eager_deopt_if_not_smi<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        object: Register,
        reason: DeoptimizeReason,
    ) where
        NodeT: EmitEagerDeoptIfNotSmiValue,
    {
        AssemblerBase::record_comment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"-- Jump to eager deopt".as_ptr(),
                __size: 22,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(source_location { __ptr: <NodeT as EmitEagerDeoptIfNotSmiValue>::value().p() }),
        );
        Self::jump_if_not_smi(this, object, Self::get_deopt_label::<NodeT>(this, node, reason), LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn make_deferred_code_ref<
        Function: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        deferred_code_gen: *mut Function,
        args: *mut T,
        args_3: *mut U,
        args_4: *mut V,
        args_5: *mut W,
    ) -> *mut Label
    where
        DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, X, Y, Z, T2), tuple_4<T, U, V, W>>:
            New<X, Y, Z, T2, T, U, V, W, *mut T, *mut T2_2, *mut T2_3, *mut T2_4>,
        Function: ToFn<X, Y, Z, T2>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code =
            Zone::make::<DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, X, Y, Z, T2), tuple_4<T, U, V, W>>>(
                MaglevCompilationInfo::zone(Self::compilation_info(this)),
                <DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, X, Y, Z, T2), tuple_4<T, U, V, W>> as New<
                    X,
                    Y,
                    Z,
                    T2,
                    T,
                    U,
                    V,
                    W,
                    *mut T,
                    *mut T2_2,
                    *mut T2_3,
                    *mut T2_4,
                >>::new(
                    Self::compilation_info(this),
                    TemporaryRegisterScope::copy_for_defer(scratch_scope),
                    <Function as ToFn<X, Y, Z, T2>>::to_fn(deferred_code_gen),
                    *args,
                    *args_3,
                    *args_4,
                    *args_5,
                ),
            );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_move<
        Function: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        Args2: Copy,
    >(
        this: *mut Self,
        deferred_code_gen: *mut Function,
        args: *mut T,
        args_3: *mut U,
        args_4: *mut V,
    ) -> *mut Label
    where
        DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, W, X, Y), tuple_3<T, U, V>>:
            New_2<W, X, Y, T, U, V, *mut Z, *mut U, Args2>,
        Function: ToFn_2<W, X, Y>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code =
            Zone::make::<DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, W, X, Y), tuple_3<T, U, V>>>(
                MaglevCompilationInfo::zone(Self::compilation_info(this)),
                <DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, W, X, Y), tuple_3<T, U, V>> as New_2<
                    W,
                    X,
                    Y,
                    T,
                    U,
                    V,
                    *mut Z,
                    *mut U,
                    Args2,
                >>::new(
                    Self::compilation_info(this),
                    TemporaryRegisterScope::copy_for_defer(scratch_scope),
                    <Function as ToFn_2<W, X, Y>>::to_fn(deferred_code_gen),
                    *args,
                    *args_3,
                    *args_4,
                ),
            );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_register_ref<
        Function: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        deferred_code_gen: *mut Function,
        args: *mut T,
        args_3: *mut U,
        args_4: *mut V,
        args_5: *mut Register,
        args_6: *mut W,
        args_7: *mut X,
    ) -> *mut Label
    where
        DeferredCodeInfoImpl_2<
            Function,
            unsafe fn(*mut Self, Y, Z, T2, u8, T2_2, T2_3),
            tuple_9<T, U, V, Register, W, X, TupleImpl1_2<T, U, V, Register, W, X>>,
        >: New_5<Y, Z, T2, T2_2, T2_3, T, U, V, W, X, *mut T, *mut U, *mut V, *mut W, *mut X>,
        Function: ToFn_3<Y, Z, T2, T2_2, T2_3>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<
            DeferredCodeInfoImpl_2<
                Function,
                unsafe fn(*mut Self, Y, Z, T2, u8, T2_2, T2_3),
                tuple_9<T, U, V, Register, W, X, TupleImpl1_2<T, U, V, Register, W, X>>,
            >,
        >(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            <DeferredCodeInfoImpl_2<
                Function,
                unsafe fn(*mut Self, Y, Z, T2, u8, T2_2, T2_3),
                tuple_9<T, U, V, Register, W, X, TupleImpl1_2<T, U, V, Register, W, X>>,
            > as New_5<Y, Z, T2, T2_2, T2_3, T, U, V, W, X, *mut T, *mut U, *mut V, *mut W, *mut X>>::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                <Function as ToFn_3<Y, Z, T2, T2_2, T2_3>>::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
                *args_7,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code<
        Function: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        Args0: Copy,
        T2_2: Copy,
        Args2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        deferred_code_gen: *mut Function,
        args: *mut T,
        args_3: *mut U,
        args_4: *mut Register,
        args_5: *mut V,
        args_6: *mut W,
    ) -> *mut Label
    where
        DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, X, Y, u8, Z, T2), tuple_6<T, U, Register, V, W>>:
            New_3<X, Y, Z, T2, T, U, V, W, Args0, *mut T2_2, Args2, *mut T2_3, *mut T2_4>,
        Function: maglev_ir::ToFn<X, Y, Z, T2>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, X, Y, u8, Z, T2), tuple_6<T, U, Register, V, W>>>(MaglevCompilationInfo::zone(Self::compilation_info(this)), <DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, X, Y, u8, Z, T2), tuple_6<T, U, Register, V, W>> as New_3<X, Y, Z, T2, T, U, V, W, Args0, *mut T2_2, Args2, *mut T2_3, *mut T2_4>>::new(Self::compilation_info(this), TemporaryRegisterScope::copy_for_defer(scratch_scope), <Function as maglev_ir::ToFn<X, Y, Z, T2>>::to_fn(deferred_code_gen), *args, *args_3, *args_4, *args_5, *args_6));
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_2<Function: Copy, T: Copy>(
        this: *mut Self,
        deferred_code_gen: *mut Function,
        args: *mut *mut T,
    ) -> *mut Label
    where
        DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, *mut T), tuple<*mut T>>: New_4<T>,
        Function: maglev_ir::ToFn_2<T>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, *mut T), tuple<*mut T>>>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            <DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, *mut T), tuple<*mut T>> as New_4<T>>::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                <Function as maglev_ir::ToFn_2<T>>::to_fn(deferred_code_gen),
                *args,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_ref_generate_code_closure<
        Function: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        deferred_code_gen: *mut Function,
        args: *mut T,
        args_3: *mut U,
    ) -> *mut Label
    where
        DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, V, W), tuple_2<T, X>>: New_8<V, W, T, U, *mut T, *mut Y>,
        Function: ToFn_4<V, W>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, V, W), tuple_2<T, X>>>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            <DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, V, W), tuple_2<T, X>> as New_8<
                V,
                W,
                T,
                U,
                *mut T,
                *mut Y,
            >>::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                <Function as ToFn_4<V, W>>::to_fn(deferred_code_gen),
                *args,
                *args_3,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_map_ref<T: Copy>(
        this: *mut Self,
        deferred_code_gen: *mut GenerateTransitionElementsKindClosure<T>,
        args: *mut Register,
        args_3: *mut Register,
        args_4: *const RegisterSnapshot,
        args_5: *const MapRef,
        args_6: *mut bool,
        args_7: *mut ZoneLabelRef,
        args_8: *mut optional<Register>,
    ) -> *mut Label
    where
        DeferredCodeInfoImpl_2<
            GenerateTransitionElementsKindClosure<T>,
            unsafe fn(*mut Self, u8, u8, RegisterSnapshot, usize, bool, usize, u16),
            TupleRegisterMapRef,
        >: New_7,
        GenerateTransitionElementsKindClosure<T>: maglev_ir::ToFn_3,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<
            DeferredCodeInfoImpl_2<
                GenerateTransitionElementsKindClosure<T>,
                unsafe fn(*mut Self, u8, u8, RegisterSnapshot, usize, bool, usize, u16),
                TupleRegisterMapRef,
            >,
        >(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            <DeferredCodeInfoImpl_2<
                GenerateTransitionElementsKindClosure<T>,
                unsafe fn(*mut Self, u8, u8, RegisterSnapshot, usize, bool, usize, u16),
                TupleRegisterMapRef,
            > as New_7>::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                <GenerateTransitionElementsKindClosure<T> as maglev_ir::ToFn_3>::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
                *args_7,
                *args_8,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_ref_fn<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        Args2: Copy,
    >(
        this: *mut Self,
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U, V, W, X)>,
        args: *mut Y,
        args_3: *mut Z,
        args_4: *mut T2,
        args_5: *mut T2_2,
        args_6: *mut T2_3,
    ) -> *mut Label
    where
        DeferredCodeInfoImpl_2<
            Option<unsafe fn(*mut Self, T, U, V, W, X)>,
            unsafe fn(*mut Self, T, U, V, W, X),
            tuple_6<Y, Z, T2, T2_2, T2_3>,
        >: New_6<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, *mut Y, *mut Z, Args2, *mut T2_2, *mut T2_3>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<
            DeferredCodeInfoImpl_2<
                Option<unsafe fn(*mut Self, T, U, V, W, X)>,
                unsafe fn(*mut Self, T, U, V, W, X),
                tuple_6<Y, Z, T2, T2_2, T2_3>,
            >,
        >(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            <DeferredCodeInfoImpl_2<
                Option<unsafe fn(*mut Self, T, U, V, W, X)>,
                unsafe fn(*mut Self, T, U, V, W, X),
                tuple_6<Y, Z, T2, T2_2, T2_3>,
            > as New_6<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, *mut Y, *mut Z, Args2, *mut T2_2, *mut T2_3>>::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                deferred_code_gen,
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    /// Note this doesn't take capturing lambdas by design, since state may
    /// change until `deferred_code_gen` is actually executed. Use either a
    /// non-capturing lambda, or a plain function pointer.
    #[inline]
    pub unsafe fn jump_to_deferred_if_condition<
        Function: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Args3: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut Function,
        args: *mut T,
        args_4: *mut U,
        args_5: *mut V,
        args_6: W,
    ) where
        Function: JumpToDeferredIfValue_2<*mut T, *mut X, *mut Y, Args3>,
        Self: MakeDeferredCode<Function, T, U, V, W, *mut T, *mut X, *mut Y, Args3, Z, T2, T2_2, T2_3>,
    {
        if FlagValues::CODE_COMMENTS.to_bool() {
            AssemblerBase::record_comment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"-- Jump to deferred code".as_ptr(),
                    __size: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(source_location {
                    __ptr: <Function as JumpToDeferredIfValue_2<*mut T, *mut X, *mut Y, Args3>>::value().p(),
                }),
            );
        }
        Self::jump_if(this, cond, <Self as MakeDeferredCode<Function, T, U, V, W, *mut T, *mut X, *mut Y, Args3, Z, T2, T2_2, T2_3>>::make_deferred_code(this, deferred_code_gen, args, args_4, args_5, args_6), LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn jump_to_deferred_if_ref<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Function: Copy,
        Args0: Copy,
        Args2: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: T,
        args: *mut U,
        args_4: *mut V,
        args_5: *mut W,
        args_6: *mut X,
        args_7: *mut Y,
    ) where
        Function: JumpToDeferredIfValue_3<Args0, *mut V, Args2, *mut Z, *mut Y>,
        Self:
            MakeDeferredCode_3<T, U, V, W, X, Y, Function, Args0, *mut V, Args2, *mut Z, *mut Y, T2, T2_2, T2_3, T2_4>,
    {
        if FlagValues::CODE_COMMENTS.to_bool() {
            AssemblerBase::record_comment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"-- Jump to deferred code".as_ptr(),
                    __size: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(source_location {
                    __ptr: <Function as JumpToDeferredIfValue_3<Args0, *mut V, Args2, *mut Z, *mut Y>>::value().p(),
                }),
            );
        }
        Self::jump_if(
            this,
            cond,
            <Self as MakeDeferredCode_3<
                T,
                U,
                V,
                W,
                X,
                Y,
                Function,
                Args0,
                *mut V,
                Args2,
                *mut Z,
                *mut Y,
                T2,
                T2_2,
                T2_3,
                T2_4,
            >>::make_deferred_code(this, deferred_code_gen, args, args_4, args_5, args_6, args_7),
            LabelDistance::Far,
        );
    }

    #[inline]
    pub unsafe fn jump_to_deferred_if_2<Function: Copy, T: Copy>(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut Function,
        args: *mut *mut T,
    ) where
        Function: JumpToDeferredIfValue_4<*mut T> + maglev_ir::ToFn_2<T>,
        DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, *mut T), tuple<*mut T>>: New_4<T>,
    {
        if FlagValues::CODE_COMMENTS.to_bool() {
            AssemblerBase::record_comment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"-- Jump to deferred code".as_ptr(),
                    __size: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(source_location {
                    __ptr: <Function as JumpToDeferredIfValue_4<*mut T>>::value().p(),
                }),
            );
        }
        Self::jump_if(
            this,
            cond,
            Self::make_deferred_code_2::<Function, T>(this, deferred_code_gen, args),
            LabelDistance::Far,
        );
    }

    #[inline]
    pub unsafe fn jump_to_deferred_if<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        Function: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: T,
        args: *mut U,
        args_4: *mut V,
        args_5: *mut W,
    ) where
        Function: JumpToDeferredIfValue<*mut U, *mut V, *mut X>,
        Self: MakeDeferredCode_2<T, U, V, W, Function, *mut U, *mut V, *mut X, Y, Z, T2>,
    {
        if FlagValues::CODE_COMMENTS.to_bool() {
            AssemblerBase::record_comment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"-- Jump to deferred code".as_ptr(),
                    __size: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(source_location {
                    __ptr: <Function as JumpToDeferredIfValue<*mut U, *mut V, *mut X>>::value().p(),
                }),
            );
        }
        Self::jump_if(
            this,
            cond,
            <Self as MakeDeferredCode_2<T, U, V, W, Function, *mut U, *mut V, *mut X, Y, Z, T2>>::make_deferred_code(
                this,
                deferred_code_gen,
                args,
                args_4,
                args_5,
            ),
            LabelDistance::Far,
        );
    }

    #[inline]
    pub unsafe fn compare_root_and_emit_eager_deopt_if<NodeT: Copy>(
        this: *mut Self,
        reg: Register,
        index: RootIndex,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut NodeT,
    ) where
        NodeT: EmitEagerDeoptIfValue,
    {
        MacroAssembler::compare_root_register(this as *mut MacroAssembler, reg, index, ComparisonMode::Default);
        Self::emit_eager_deopt_if::<NodeT>(this, cond, reason, node);
    }

    #[inline]
    pub unsafe fn call_builtin_args_4<
        Args0: Copy,
        T: Copy,
        Args2: Copy,
        Args3: Copy,
        U: Copy,
        const BUILTIN: i32,
        Args1: Copy,
        Args4: Copy,
        V: Copy,
        W: Copy,
    >(
        this: *mut Self,
        args: *mut Args0,
        args_2: *mut T,
        args_3: *mut Args2,
        args_4: *mut Args3,
        args_5: U,
    ) where
        *mut Self: MoveArgumentsForBuiltin_2<Args0, T, Args2, Args3, U, BUILTIN, Args1, Args4, V, W>,
    {
        <*mut Self as MoveArgumentsForBuiltin_2<Args0, T, Args2, Args3, U, BUILTIN, Args1, Args4, V, W>>::move_arguments_for_builtin(this, args, args_2, args_3, args_4, args_5);
        Self::call_builtin(this, BUILTIN);
    }

    #[inline]
    pub unsafe fn call_builtin_args<
        T: Copy,
        U: Copy,
        V: Copy,
        const BUILTIN: i32,
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        W: Copy,
        const N: usize,
        const M: usize,
        X: Copy,
    >(
        this: *mut Self,
        args: *mut T,
        args_2: *mut U,
        args_3: *mut V,
    ) where
        *mut Self: MoveArgumentsForBuiltin<T, U, V, BUILTIN, Args0, Args1, Args2, W, N, M, X>,
    {
        <*mut Self as MoveArgumentsForBuiltin<T, U, V, BUILTIN, Args0, Args1, Args2, W, N, M, X>>::move_arguments_for_builtin(this, args, args_2, args_3);
        Self::call_builtin(this, BUILTIN);
    }

    #[inline]
    pub unsafe fn call_builtin_args_2<
        T: Copy,
        U: Copy,
        const BUILTIN: i32,
        Args0: Copy,
        Args1: Copy,
        V: Copy,
        const N: usize,
        const M: usize,
        W: Copy,
    >(
        this: *mut Self,
        args: *mut T,
        args_2: *mut U,
    ) where
        *mut Self: MoveArgumentsForBuiltin_3<T, U, BUILTIN, Args0, Args1, V, N, M, W>,
    {
        <*mut Self as MoveArgumentsForBuiltin_3<T, U, BUILTIN, Args0, Args1, V, N, M, W>>::move_arguments_for_builtin(
            this, args, args_2,
        );
        Self::call_builtin(this, BUILTIN);
    }

    #[inline]
    pub unsafe fn call_builtin_args_move<
        Args0: Copy,
        T: Copy,
        Args2: Copy,
        Args3: Copy,
        const BUILTIN: i32,
        Args1: Copy,
        U: Copy,
    >(
        this: *mut Self,
        args: *mut Args0,
        args_2: *mut T,
        args_3: *mut Args2,
        args_4: *mut Args3,
    ) where
        *mut Self: MoveArgumentsForBuiltin_4<Args0, T, Args2, Args3, BUILTIN, Args1, U>,
    {
        <*mut Self as MoveArgumentsForBuiltin_4<Args0, T, Args2, Args3, BUILTIN, Args1, U>>::move_arguments_for_builtin(
            this, args, args_2, args_3, args_4,
        );
        Self::call_builtin(this, BUILTIN);
    }

    #[inline]
    pub unsafe fn call_builtin_args_input<
        Args1: Copy,
        Args3: Copy,
        Args5: Copy,
        Args6: Copy,
        const BUILTIN: i32,
        T: Copy,
    >(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Args1,
        args_3: *mut Input,
        args_4: *mut Args3,
        args_5: *mut Args3,
        args_6: *mut Args5,
        args_7: *mut Args6,
    ) where
        *mut Self: MoveArgumentsForBuiltin_5<Args1, Args3, Args5, Args6, BUILTIN, T>,
    {
        <*mut Self as MoveArgumentsForBuiltin_5<Args1, Args3, Args5, Args6, BUILTIN, T>>::move_arguments_for_builtin(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        );
        Self::call_builtin(this, BUILTIN);
    }

    #[inline]
    pub unsafe fn call_builtin_args_3<T: Copy, const BUILTIN: i32, Args0: Copy, U: Copy>(this: *mut Self, args: *mut T)
    where
        *mut Self: MoveArgumentsForBuiltin_6<T, BUILTIN, Args0, U>,
    {
        <*mut Self as MoveArgumentsForBuiltin_6<T, BUILTIN, Args0, U>>::move_arguments_for_builtin(this, args);
        Self::call_builtin(this, BUILTIN);
    }

    #[inline]
    pub unsafe fn call_builtin_args_tagged_index<
        T: Copy,
        U: Copy,
        Args3: Copy,
        const BUILTIN: i32,
        Args1: Copy,
        Args2: Copy,
    >(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut T,
        args_3: *mut U,
        args_4: *mut Args3,
        args_5: *mut TaggedTaggedIndex,
        args_6: *mut Handle<FeedbackVector>,
    ) where
        *const tuple_6<T, U, Args3, TaggedTaggedIndex, Handle<FeedbackVector>>: TupleForEachWithIndexImpl<
                MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Args1, Args2, Args3>,
                *mut MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Args1, Args2, Args3>,
            >,
    {
        move_arguments_for_builtin_tagged_index::<T, U, Args3, BUILTIN, Args1, Args2>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::call_builtin(this, BUILTIN);
    }

    pub unsafe fn check_and_emit_deferred_write_barrier<T: Copy, const STORE_MODE: u32, U: Copy>(
        this: *mut Self,
        mut object: Register,
        mut offset: T,
        mut value: Register,
        mut register_snapshot: RegisterSnapshot,
        mut value_is_compressed: ValueIsCompressed,
        value_can_be_smi: ValueCanBeSmi,
    ) where
        DeferredCodeInfoImpl_2<
            CheckAndEmitDeferredWriteBarrierClosure<STORE_MODE>,
            unsafe fn(*mut Self, usize, u8, U, u8, RegisterSnapshot, u32),
            tuple_9<
                ZoneLabelRef,
                Register,
                T,
                Register,
                RegisterSnapshot,
                ValueIsCompressed,
                TupleImpl1_2<ZoneLabelRef, Register, T, Register, RegisterSnapshot, ValueIsCompressed>,
            >,
        >: New_5<
                usize,
                u8,
                U,
                RegisterSnapshot,
                u32,
                ZoneLabelRef,
                Register,
                T,
                RegisterSnapshot,
                ValueIsCompressed,
                *mut ZoneLabelRef,
                *mut Register,
                *mut T,
                *mut RegisterSnapshot,
                *mut ValueIsCompressed,
            >,
        CheckAndEmitDeferredWriteBarrierClosure<STORE_MODE>: ToFn_3<usize, u8, U, RegisterSnapshot, u32>,
    {
        let mut done = ZoneLabelRef::from_maglev_assembler(this);
        let deferred_write_barrier = Self::make_deferred_code_register_ref::<
            CheckAndEmitDeferredWriteBarrierClosure<STORE_MODE>,
            ZoneLabelRef,
            Register,
            T,
            RegisterSnapshot,
            ValueIsCompressed,
            usize,
            u8,
            U,
            RegisterSnapshot,
            u32,
        >(
            this,
            &mut CheckAndEmitDeferredWriteBarrierClosure::<STORE_MODE> { _empty: 0 },
            &raw mut done,
            &raw mut object,
            &raw mut offset,
            &raw mut value,
            &raw mut register_snapshot,
            &raw mut value_is_compressed,
        );
        MacroAssembler::maybe_jump_if_read_only_or_small_smi(
            this as *mut MacroAssembler,
            value,
            ZoneLabelRef::deref(&raw mut done),
        );
        if !matches!(value_can_be_smi, ValueCanBeSmi::ValueCannotBeSmi) {
            Self::jump_if_smi(this, value, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
        }
        rt::object!(temp = TemporaryRegisterScope::construct(this));
        let scratch = TemporaryRegisterScope::acquire_scratch(temp);
        MacroAssembler::check_page_flag(
            this as *mut MacroAssembler,
            object,
            scratch,
            MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING_MASK.to_usize() as i32,
            Condition::NotEqual,
            deferred_write_barrier,
            LabelDistance::Far,
        );
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::deref(&raw mut done));
    }
}

pub const LOAD_SIZE_I32: i32 = size_of::<u32>() as i32;

pub const LOAD_SIZE_ELEMENTS_KIND: i32 = size_of::<u8>() as i32;

impl ValueIsCompressed {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn value_is_compressed(number: u32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl MaglevAssembler {
    // Whether tagged constants (Smis, read-only roots and compressed heap
    // objects) can be stored as immediates, i.e. whether the overloads below are
    // implemented.

    pub const SUPPORTS_STORE_TAGGED_CONSTANT: bool = true;

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> NativeContextRef {
        JSHeapBroker::target_native_context(MaglevCodeGenState::broker(Self::code_gen_state(this)))
    }

    #[inline]
    pub unsafe fn code_gen_state(this: *const Self) -> *mut MaglevCodeGenState { (*this).code_gen_state }

    #[inline]
    pub unsafe fn safepoint_table_builder(this: *const Self) -> *mut MaglevSafepointTableBuilder {
        MaglevCodeGenState::safepoint_table_builder(Self::code_gen_state(this))
    }

    #[inline]
    pub unsafe fn compilation_info(this: *const Self) -> *mut MaglevCompilationInfo {
        MaglevCodeGenState::compilation_info(Self::code_gen_state(this))
    }

    #[inline]
    pub unsafe fn scratch_register_scope(this: *const Self) -> *mut TemporaryRegisterScope {
        (*this).scratch_register_scope
    }

    #[inline]
    pub unsafe fn get_frame_pointer_offset_for_stack_slot_i32(this: *mut Self, index: i32) -> i32 {
        StandardFrameConstants::EXPRESSIONS_OFFSET.wrapping_sub(index.wrapping_mul(SYSTEM_POINTER_SIZE))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerVtable {
    pub destroy: unsafe fn(*mut MaglevAssembler),
    pub delete: unsafe fn(*mut MaglevAssembler),
    pub aborted_code_generation: unsafe fn(*mut MaglevAssembler),
    pub patch_in_heap_number_request: unsafe fn(*mut MaglevAssembler, usize, usize),
    pub load_from_constants_table: unsafe fn(*mut MaglevAssembler, u8, i32),
    pub load_root_register_offset: unsafe fn(*mut MaglevAssembler, u8, isize),
    pub load_root_relative: unsafe fn(*mut MaglevAssembler, u8, i32),
    pub store_root_relative: unsafe fn(*mut MaglevAssembler, i32, u8),
    pub load_root: unsafe fn(*mut MaglevAssembler, u8, u16),
}

pub static MAGLEV_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MaglevAssemblerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerVtable {
        destroy: MaglevAssembler::destroy,
        delete: |p0| unsafe {
            MaglevAssembler::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        aborted_code_generation: |p0| unsafe { AssemblerBase::aborted_code_generation(p0 as *mut AssemblerBase) },
        patch_in_heap_number_request: |p0, p1, p2| unsafe {
            Assembler::patch_in_heap_number_request(p0 as *mut Assembler, p1, rt::same_bytes(p2))
        },
        load_from_constants_table: |p0, p1, p2| unsafe {
            MacroAssembler::load_from_constants_table(p0 as *mut MacroAssembler, rt::same_bytes(p1), p2)
        },
        load_root_register_offset: |p0, p1, p2| unsafe {
            MacroAssembler::load_root_register_offset(p0 as *mut MacroAssembler, rt::same_bytes(p1), p2)
        },
        load_root_relative: |p0, p1, p2| unsafe {
            MacroAssembler::load_root_relative(p0 as *mut MacroAssembler, rt::same_bytes(p1), p2)
        },
        store_root_relative: |p0, p1, p2| unsafe {
            MacroAssembler::store_root_relative(p0 as *mut MacroAssembler, p1, rt::same_bytes(p2))
        },
        load_root: |p0, p1, p2| unsafe {
            MacroAssembler::load_root(p0 as *mut MacroAssembler, rt::same_bytes(p1), RootIndex::root_index(p2))
        },
    },
},));

/// Shared logic for per-architecture TemporaryRegisterScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporaryRegisterScopeBase {
    pub masm: *mut MaglevAssembler,
    pub prev_scope: *mut TemporaryRegisterScope,
    pub available: RegListBase<Register>,
    pub available_double: RegListBase<XMMRegister>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporaryRegisterScopeBaseSavedData {
    pub available: RegListBase<Register>,
    pub available_double: RegListBase<XMMRegister>,
}

impl TemporaryRegisterScopeBase {
    #[inline]
    pub unsafe fn construct(this: *mut Self, masm: *mut MaglevAssembler) {
        (*this).masm = masm;
        (*this).prev_scope = (*masm).scratch_register_scope;
        if !(*masm).scratch_register_scope.is_null() {
            (*this).available = (*((*this).prev_scope as *mut Self)).available;
        } else {
            (*this).available = RegListBase::<Register>::new();
        }
        if !(*masm).scratch_register_scope.is_null() {
            (*this).available_double = (*((*this).prev_scope as *mut Self)).available_double;
        } else {
            (*this).available_double = RegListBase::<XMMRegister>::new();
        }
        (*(*this).masm).scratch_register_scope = this as *mut TemporaryRegisterScope;
    }

    #[inline]
    pub unsafe fn construct_with_saved_data(
        this: *mut Self,
        masm: *mut MaglevAssembler,
        saved_data: TemporaryRegisterScopeBaseSavedData,
    ) {
        (*this).masm = masm;
        (*this).prev_scope = (*masm).scratch_register_scope;
        (*this).available = saved_data.available;
        (*this).available_double = saved_data.available_double;
        (*(*this).masm).scratch_register_scope = this as *mut TemporaryRegisterScope;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).masm).scratch_register_scope = (*this).prev_scope;
        // TODO(leszeks): Clear used registers.
    }

    #[inline]
    pub unsafe fn reset_to_default(this: *mut Self) {
        (*this).available = RegListBase::<Register>::new();
        (*this).available_double = RegListBase::<XMMRegister>::new();
        TemporaryRegisterScope::reset_to_default_impl(this as *mut TemporaryRegisterScope);
    }

    #[inline]
    pub unsafe fn acquire(this: *mut Self) -> Register {
        check!(!(*this).available.is_empty(), c"!available_.is_empty()");
        RegListBase::<Register>::pop_first(&raw mut (*this).available)
    }

    #[inline]
    pub unsafe fn include(this: *mut Self, list: RegListBase<Register>) {
        (*this).available = (*this).available.bitor(list);
    }

    #[inline]
    pub unsafe fn acquire_double(this: *mut Self) -> XMMRegister {
        check!(!(*this).available_double.is_empty(), c"!available_double_.is_empty()");
        RegListBase::<XMMRegister>::pop_first(&raw mut (*this).available_double)
    }

    #[inline]
    pub unsafe fn include_double(this: *mut Self, list: RegListBase<XMMRegister>) {
        (*this).available_double = (*this).available_double.bitor(list);
    }

    #[inline]
    pub unsafe fn available(this: *mut Self) -> RegListBase<Register> { (*this).available }

    #[inline]
    pub unsafe fn set_available(this: *mut Self, list: RegListBase<Register>) { (*this).available = list; }

    #[inline]
    pub unsafe fn copy_for_defer_base(this: *mut Self) -> TemporaryRegisterScopeBaseSavedData {
        TemporaryRegisterScopeBaseSavedData { available: (*this).available, available_double: (*this).available_double }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveRegisterStateForCall {
    pub masm: *mut MaglevAssembler,
    pub snapshot: RegisterSnapshot,
}

impl SaveRegisterStateForCall {
    #[inline]
    pub unsafe fn new(masm: *mut MaglevAssembler, snapshot: RegisterSnapshot) -> Self {
        let this = Self { masm, snapshot };
        MacroAssembler::push_all(masm as *mut MacroAssembler, this.snapshot.live_registers);
        MacroAssembler::push_all_xmm_register(
            masm as *mut MacroAssembler,
            this.snapshot.live_double_registers,
            DOUBLE_SIZE,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MacroAssembler::pop_all_xmm_register(
            (*this).masm as *mut MacroAssembler,
            (*this).snapshot.live_double_registers,
            DOUBLE_SIZE,
        );
        MacroAssembler::pop_all((*this).masm as *mut MacroAssembler, (*this).snapshot.live_registers);
    }

    #[inline]
    pub unsafe fn define_safepoint(this: *mut Self) {
        // TODO(leszeks): Avoid emitting safepoints when there are no registers to
        // save.
        rt::object!(
            MaglevSafepointTableBuilderSafepoint,
            safepoint = MaglevSafepointTableBuilder::define_safepoint(
                MaglevAssembler::safepoint_table_builder((*this).masm),
                (*this).masm as *mut Assembler
            )
        );
        let mut pushed_reg_index: i32 = 0;
        let mut begin = (*this).snapshot.live_registers.begin();
        let end = (*this).snapshot.live_registers.end();
        while RegListBaseIterator::<Register>::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::<Register>::deref(&raw mut begin);
            if (*this).snapshot.live_tagged_registers.has(reg) {
                MaglevSafepointTableBuilderSafepoint::define_tagged_register(safepoint, pushed_reg_index);
            }
            pushed_reg_index = pushed_reg_index.wrapping_add(1);
            RegListBaseIterator::<Register>::inc(&raw mut begin);
        }
        let num_double_slots =
            ((*this).snapshot.live_double_registers.count() as i32).wrapping_mul(DOUBLE_SIZE / SYSTEM_POINTER_SIZE);
        MaglevSafepointTableBuilderSafepoint::set_num_extra_spill_slots(
            safepoint,
            pushed_reg_index.wrapping_add(num_double_slots) as u8,
        );
    }
}

impl rt::Destroy for SaveRegisterStateForCall {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveRegisterStateForCall) { SaveRegisterStateForCall::destroy(this) }
}

impl ZoneLabelRef {
    #[inline]
    pub unsafe fn from_maglev_assembler(masm: *mut MaglevAssembler) -> Self {
        Self::new(MaglevCompilationInfo::zone(MaglevAssembler::compilation_info(masm)))
    }
}

impl MaglevAssembler {
    // ---
    // Deopt
    // ---

    #[inline]
    pub unsafe fn is_deopt_label(this: *mut Self, label: *mut Label) -> bool {
        let range = MaglevCodeGenState::eager_deopts((*this).code_gen_state);
        for deopt in
            rt::values(VectorEagerDeoptInfo::begin_const(range).__i, VectorEagerDeoptInfo::end_const(range).__i)
        {
            if DeoptInfo::deopt_entry_label(deopt as *mut DeoptInfo) == label {
                return true;
            }
        }
        false
    }
}

/// Helpers for pushing arguments.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepeatIterator {
    pub val: Register,
    pub count: i32,
}

impl RepeatIterator {
    #[inline]
    pub unsafe fn new(val: Register, count: i32) -> Self { Self { val, count } }

    #[inline]
    pub unsafe fn deref(self) -> Register { self.val }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).count = (*this).count.wrapping_sub(1);
        this
    }

    #[inline]
    pub unsafe fn ne(self, that: Self) -> bool { self.count != that.count }
}

impl Dec for RepeatIterator {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { RepeatIterator::dec(this) }
}

pub unsafe fn repeat_value(val: Register, count: i32) -> iterator_range<RepeatIterator> {
    make_iterator_range::<RepeatIterator>(RepeatIterator::new(val, 0), RepeatIterator::new(val, count))
}

// General helpers.

#[inline]
pub unsafe fn to_condition(cond: AssertCondition) -> Condition {
    match cond {
        AssertCondition::Equal => Condition::Equal,
        AssertCondition::NotEqual => Condition::NotEqual,
        AssertCondition::LessThan => Condition::LessThan,
        AssertCondition::LessThanEqual => Condition::LessThanEqual,
        AssertCondition::GreaterThan => Condition::GreaterThan,
        AssertCondition::GreaterThanEqual => Condition::GreaterThanEqual,
        AssertCondition::UnsignedLessThan => Condition::UnsignedLessThan,
        AssertCondition::UnsignedLessThanEqual => Condition::UnsignedLessThanEqual,
        AssertCondition::UnsignedGreaterThan => Condition::UnsignedGreaterThan,
        AssertCondition::UnsignedGreaterThanEqual => Condition::UnsignedGreaterThanEqual,
    }
}

#[inline]
pub unsafe fn condition_for(operation: Operation) -> Condition {
    match operation {
        Operation::Equal | Operation::StrictEqual => Condition::Equal,
        Operation::LessThan => Condition::LessThan,
        Operation::LessThanOrEqual => Condition::LessThanEqual,
        Operation::GreaterThan => Condition::GreaterThan,
        Operation::GreaterThanOrEqual => Condition::GreaterThanEqual,
        _ => unreachable!(),
    }
}

#[inline]
pub unsafe fn unsigned_condition_for(operation: Operation) -> Condition {
    match operation {
        Operation::Equal | Operation::StrictEqual => Condition::Equal,
        Operation::LessThan => Condition::UnsignedLessThan,
        Operation::LessThanOrEqual => Condition::UnsignedLessThanEqual,
        Operation::GreaterThan => Condition::UnsignedGreaterThan,
        Operation::GreaterThanOrEqual => Condition::UnsignedGreaterThanEqual,
        _ => unreachable!(),
    }
}

/// Helper for copies by value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyForDeferredByValue<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> CopyForDeferredByValue<T> {
    #[inline]
    pub unsafe fn copy(compilation_info: *mut MaglevCompilationInfo, node: T) -> T { node }
}

pub unsafe fn copy_for_deferred<T: Copy>(compilation_info: *mut MaglevCompilationInfo, value: T) -> T {
    CopyForDeferredByValue::<T>::copy(compilation_info, value)
}

pub unsafe fn copy_for_deferred_ref<T: Copy>(compilation_info: *mut MaglevCompilationInfo, value: T) -> T {
    CopyForDeferredByValue::<T>::copy(compilation_info, value)
}

pub unsafe fn copy_for_deferred_ref_map_compare(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut MapCompare,
) -> MapCompare {
    CopyForDeferredByValue::<MapCompare>::copy(compilation_info, *value)
}

pub unsafe fn copy_for_deferred_value<T: Copy>(compilation_info: *mut MaglevCompilationInfo, value: T) -> T {
    CopyForDeferredByValue::<T>::copy(compilation_info, value)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCodeInfoImpl_2<Function, T, U> {
    pub base: DeferredCodeInfo,
    pub function: Option<T>,
    pub args: U,
    pub deferred_scratch: TemporaryRegisterScopeSavedData,
    pub _of: std::marker::PhantomData<Function>,
}

pub type DeferredCodeInfoImplEnsureWritableFastElementsClosure = DeferredCodeInfoImpl_2<
    EnsureWritableFastElementsClosure,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot),
    TupleRegisterRegisterSnapshotZoneLabelRef,
>;

pub type DeferredCodeInfoImplToBooleanClosure = DeferredCodeInfoImpl_2<
    MaglevAssemblerToBooleanClosure,
    unsafe fn(*mut MaglevAssembler, u8, usize, usize),
    TupleZoneLabelRefZoneLabelRefRegister,
>;

pub type DeferredCodeInfoImplToBooleanClosure_2 = DeferredCodeInfoImpl_2<
    MaglevAssemblerToBooleanClosure_2,
    unsafe fn(*mut MaglevAssembler, u8, usize, usize),
    TupleZoneLabelRefZoneLabelRefRegister,
>;

pub type DeferredCodeInfoImplToBooleanClosure_3 = DeferredCodeInfoImpl_2<
    MaglevAssemblerToBooleanClosure_3,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize),
    TupleRegisterZoneLabelRef_2,
>;

pub type DeferredCodeInfoImplCheckAndEmitDeferredWriteBarrierClosure = DeferredCodeInfoImpl_2<
    CheckAndEmitDeferredWriteBarrierClosure<{ MaglevAssemblerStoreMode::Field as u32 }>,
    unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32),
    TupleRegisterRegisterValueIsCompressed,
>;

pub type DeferredCodeInfoImplCheckAndEmitDeferredWriteBarrierClosure_2 = DeferredCodeInfoImpl_2<
    CheckAndEmitDeferredWriteBarrierClosure<{ MaglevAssemblerStoreMode::FixedArrayElement as u32 }>,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32),
    TupleRegisterRegisterValueIsCompressed_2,
>;

pub type DeferredCodeInfoImplCheckAndEmitDeferredTrustedPointerWriteBarrierClosure = DeferredCodeInfoImpl_2<
    CheckAndEmitDeferredTrustedPointerWriteBarrierClosure,
    unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag),
    TupleRegisterRegisterTrustedPointerTag,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure = DeferredCodeInfoImpl_2<
    FunctionEntryStackCheckGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32),
    TupleFunctionEntryStackCheck,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_2 = DeferredCodeInfoImpl_2<
    CheckedObjectToIndexGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex),
    TupleRegisterCheckedObjectToIndex,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_3 = DeferredCodeInfoImpl_2<
    CheckMapsWithMigrationAndDeoptGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt),
    TupleMapCompare,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_4 = DeferredCodeInfoImpl_2<
    CheckMapsWithMigrationGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration),
    TupleZoneLabelRefMapCompare,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_5 = DeferredCodeInfoImpl_2<
    MigrateMapIfNeededGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded),
    TupleZoneLabelRefRegisterRegister_6,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_6 = DeferredCodeInfoImpl_2<
    LoadContextSlotGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize),
    TupleRegisterZoneLabelRef,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_7 = DeferredCodeInfoImpl_2<
    LoadTaggedFieldByFieldIndexGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize),
    TupleRegisterRegisterSnapshotRegister,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_8 = DeferredCodeInfoImpl_2<
    CheckValueEqualsStringGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8),
    TupleZoneLabelRefDeoptimizeReason,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_9 = DeferredCodeInfoImpl_2<
    StoreContextSlotWithWriteBarrierGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
    TupleRegisterRegisterZoneLabelRef,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_10 = DeferredCodeInfoImpl_2<
    CheckDerivedConstructResultGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult),
    tuple<*mut CheckDerivedConstructResult>,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_11 = DeferredCodeInfoImpl_2<
    HasInPrototypeChainGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    TupleRegisterRegisterRegister,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_12 = DeferredCodeInfoImpl_2<
    MaybeGrowFastElementsGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements),
    TupleRegisterRegister_4,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_13 = DeferredCodeInfoImpl_2<
    Int32ToNumberGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber),
    TupleRegisterZoneLabelRefInt32ToNumber,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_14 = DeferredCodeInfoImpl_2<
    Uint32ToNumberGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber),
    TupleRegisterUint32ToNumber,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_15 = DeferredCodeInfoImpl_2<
    IntPtrToNumberGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber),
    TupleRegisterIntPtrToNumber,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_16 = DeferredCodeInfoImpl_2<
    HoleyFloat64ToTaggedGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, usize),
    tuple_2<Register, ZoneLabelRef>,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_17 = DeferredCodeInfoImpl_2<
    ToNumberOrNumericGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize),
    TupleRegisterToNumberOrNumeric,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_18 = DeferredCodeInfoImpl_2<
    ThrowReferenceErrorIfTdzHoleGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole),
    tuple<*mut ThrowReferenceErrorIfTdzHole>,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_19 = DeferredCodeInfoImpl_2<
    ThrowSuperNotCalledIfTdzHoleGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole),
    tuple<*mut ThrowSuperNotCalledIfTdzHole>,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_20 = DeferredCodeInfoImpl_2<
    ThrowSuperAlreadyCalledIfNotTdzHoleGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole),
    tuple<*mut ThrowSuperAlreadyCalledIfNotTdzHole>,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_21 = DeferredCodeInfoImpl_2<
    ThrowIfNotCallableGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable),
    tuple<*mut ThrowIfNotCallable>,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_22 = DeferredCodeInfoImpl_2<
    ThrowIfNotSuperConstructorGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor),
    tuple<*mut ThrowIfNotSuperConstructor>,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_23 = DeferredCodeInfoImpl_2<
    CheckedInternalizedStringGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8),
    TupleCheckedInternalizedString,
>;

pub type DeferredCodeInfoImplGenerateTransitionElementsKindClosure = DeferredCodeInfoImpl_2<
    GenerateTransitionElementsKindClosure<TransitionElementsKindOrCheckMap>,
    unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16),
    TupleRegisterMapRef,
>;

pub type DeferredCodeInfoImplGenerateTransitionElementsKindClosure_2 = DeferredCodeInfoImpl_2<
    GenerateTransitionElementsKindClosure<TransitionElementsKind>,
    unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16),
    TupleRegisterMapRef,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_24 = DeferredCodeInfoImpl_2<
    HandleNoHeapWritesInterruptGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, usize, *mut Node),
    tuple_2<ZoneLabelRef, *mut Node>,
>;

pub type DeferredCodeInfoImplJumpIfUndefinedNanClosure = DeferredCodeInfoImpl_2<
    JumpIfUndefinedNanClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize),
    TupleRegisterZoneLabelRef_3,
>;

pub type DeferredCodeInfoImplJumpIfHoleNanClosure = DeferredCodeInfoImpl_2<
    JumpIfHoleNanClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize),
    TupleRegisterZoneLabelRef_3,
>;

pub type DeferredCodeInfoImplStringFromCharCodeClosure = DeferredCodeInfoImpl_2<
    StringFromCharCodeClosure,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8),
    TupleZoneLabelRefRegisterRegister_5,
>;

pub type DeferredCodeInfoImplStringCharCodeOrCodePointAtClosure = DeferredCodeInfoImpl_2<
    StringCharCodeOrCodePointAtClosure,
    unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8),
    TupleRegisterSnapshotRegisterBuiltinStringPrototypeCharCodeOrCodePointAtMode,
>;

pub type DeferredCodeInfoImplTruncateDoubleToInt32Closure = DeferredCodeInfoImpl_2<
    TruncateDoubleToInt32Closure,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize),
    TupleRegisterXMMRegister,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_25 = DeferredCodeInfoImpl_2<
    LoadDictionaryFieldGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8),
    TupleLoadDictionaryField,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_26 = DeferredCodeInfoImpl_2<
    Int32DivideGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, usize, usize, u8),
    TupleZoneLabelRefRegister,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_27 = DeferredCodeInfoImpl_2<
    Int32ModulusWithOverflowGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow),
    TupleRegisterZoneLabelRef_6,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_28 = DeferredCodeInfoImpl_2<
    Int32ModulusWithOverflowGenerateCodeClosure_2,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow),
    TupleRegisterInt32ModulusWithOverflow,
>;

pub type DeferredCodeInfoImplGenerateCodeClosure_29 = DeferredCodeInfoImpl_2<
    Int32DivideWithOverflowGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow),
    TupleRegisterZoneLabelRef_5,
>;

pub type DeferredCodeInfoImplFn = DeferredCodeInfoImpl_2<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize),
    TupleRegisterI32,
>;

pub type DeferredCodeInfoImplFn_2 = DeferredCodeInfoImpl_2<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize),
    TupleRegisterRegister_3,
>;

pub type DeferredCodeInfoImplFn_3 = DeferredCodeInfoImpl_2<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32),
    TupleNodePtrZoneLabelRef,
>;

pub type DeferredCodeInfoImplFn_4 = DeferredCodeInfoImpl_2<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32),
    TupleReduceInterruptBudgetForLoop,
>;

impl DeferredCodeInfoImplEnsureWritableFastElementsClosure {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: Register,
        args_7: RegisterSnapshot,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterRegisterSnapshotZoneLabelRef::with_u(
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<Register>(compilation_info, args_6),
                copy_for_deferred_ref::<RegisterSnapshot>(compilation_info, args_7),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const DEFERRED_CODE_INFO_IMPL_ENSURE_WRITABLE_FAST_ELEMENTS_CLOSURE_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref_2::<usize, u8, u8, RegisterSnapshot, ZoneLabelRef, Register, Register, RegisterSnapshot>(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleRegisterRegisterSnapshotZoneLabelRef,
                *mut MaglevAssembler,
                ZoneLabelRef,
                Register,
                Register,
                RegisterSnapshot,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                *mut Register,
                *mut Register,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                IntegerSequence0_1_2_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplToBooleanClosure {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
        args: Register,
        args_5: ZoneLabelRef,
        args_6: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRefZoneLabelRefRegister::with_u(
                copy_for_deferred_ref::<Register>(compilation_info, args),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_5),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_6),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const DEFERRED_CODE_INFO_IMPL_TO_BOOLEAN_CLOSURE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_4::<
            Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
            *mut TupleRegisterZoneLabelRef_4,
            *mut Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
            TupleRegisterZoneLabelRef_4,
        >(
            (*this).function,
            &mut tuple_cat_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleZoneLabelRefZoneLabelRefRegister,
                *mut MaglevAssembler,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
                *mut *mut MaglevAssembler,
                *mut Register,
                *mut ZoneLabelRef,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                TupleZoneLabelRefZoneLabelRefRegister,
                IntegerSequence0_1_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplToBooleanClosure_2 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
        args: Register,
        args_5: ZoneLabelRef,
        args_6: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRefZoneLabelRefRegister::with_u(
                copy_for_deferred_ref::<Register>(compilation_info, args),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_5),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_6),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const DEFERRED_CODE_INFO_IMPL_TO_BOOLEAN_CLOSURE_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_4::<
            Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
            *mut TupleRegisterZoneLabelRef_4,
            *mut Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
            TupleRegisterZoneLabelRef_4,
        >(
            (*this).function,
            &mut tuple_cat_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleZoneLabelRefZoneLabelRefRegister,
                *mut MaglevAssembler,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
                *mut *mut MaglevAssembler,
                *mut Register,
                *mut ZoneLabelRef,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                TupleZoneLabelRefZoneLabelRefRegister,
                IntegerSequence0_1_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplToBooleanClosure_3 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
        args: Register,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterZoneLabelRef_2::with_u(
                copy_for_deferred_ref::<Register>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_6),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_7),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const DEFERRED_CODE_INFO_IMPL_TO_BOOLEAN_CLOSURE_3_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref_2::<u8, u8, usize, usize, Register, Register, ZoneLabelRef, ZoneLabelRef>(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleRegisterZoneLabelRef_2,
                *mut MaglevAssembler,
                Register,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
                *mut *mut MaglevAssembler,
                *mut Register,
                *mut Register,
                *mut ZoneLabelRef,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                IntegerSequence0_1_2_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplCheckAndEmitDeferredWriteBarrierClosure {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: i32,
        args_7: Register,
        args_8: RegisterSnapshot,
        args_9: ValueIsCompressed,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterRegisterValueIsCompressed::new_0(
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<i32>(compilation_info, args_6),
                copy_for_deferred_ref::<Register>(compilation_info, args_7),
                copy_for_deferred_ref::<RegisterSnapshot>(compilation_info, args_8),
                copy_for_deferred_ref::<ValueIsCompressed>(compilation_info, args_9),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_CHECK_AND_EMIT_DEFERRED_WRITE_BARRIER_CLOSURE_VTABLE.0.0.slots
                as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_tuple_2::<
            Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>,
            *mut TupleZoneLabelRefRegisterI32_2,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>,
            TupleZoneLabelRefRegisterI32_2,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            (*this).function,
            &mut tuple_cat_maglev_assembler_tuple_2::<ZoneLabelRef, Register, i32, RegisterSnapshot, ValueIsCompressed>(
                &mut make_tuple_14::<*mut MaglevAssembler>(masm),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImplCheckAndEmitDeferredWriteBarrierClosure_2 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: Register,
        args_7: Register,
        args_8: RegisterSnapshot,
        args_9: ValueIsCompressed,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterRegisterValueIsCompressed_2::new_0(
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<Register>(compilation_info, args_6),
                copy_for_deferred_ref::<Register>(compilation_info, args_7),
                copy_for_deferred_ref::<RegisterSnapshot>(compilation_info, args_8),
                copy_for_deferred_ref::<ValueIsCompressed>(compilation_info, args_9),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_CHECK_AND_EMIT_DEFERRED_WRITE_BARRIER_CLOSURE_2_VTABLE.0.0.slots
                as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_tuple_2::<
            Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>,
            *mut TupleZoneLabelRefRegisterRegister_2,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>,
            TupleZoneLabelRefRegisterRegister_2,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            (*this).function,
            &mut tuple_cat_maglev_assembler_tuple_2::<
                ZoneLabelRef,
                Register,
                Register,
                RegisterSnapshot,
                ValueIsCompressed,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplCheckAndEmitDeferredTrustedPointerWriteBarrierClosure {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: i32,
        args_7: Register,
        args_8: RegisterSnapshot,
        args_9: TrustedPointerTag,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterRegisterTrustedPointerTag::new_0(
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<i32>(compilation_info, args_6),
                copy_for_deferred_ref::<Register>(compilation_info, args_7),
                copy_for_deferred_ref::<RegisterSnapshot>(compilation_info, args_8),
                copy_for_deferred_ref::<TrustedPointerTag>(compilation_info, args_9),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_CHECK_AND_EMIT_DEFERRED_TRUSTED_POINTER_WRITE_BARRIER_CLOSURE_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_tuple_2::<
            Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>,
            *mut TupleZoneLabelRefRegisterI32,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>,
            TupleZoneLabelRefRegisterI32,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            (*this).function,
            &mut tuple_cat_maglev_assembler_tuple_2::<ZoneLabelRef, Register, i32, RegisterSnapshot, TrustedPointerTag>(
                &mut make_tuple_14::<*mut MaglevAssembler>(masm),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>,
        args: ZoneLabelRef,
        args_5: *mut FunctionEntryStackCheck,
        args_6: Builtin,
        args_7: i32,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleFunctionEntryStackCheck::with_u(
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred::<*mut FunctionEntryStackCheck>(compilation_info, args_5),
                copy_for_deferred_ref::<Builtin>(compilation_info, args_6),
                copy_for_deferred_value::<i32>(compilation_info, args_7),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref_2::<
            usize,
            *mut FunctionEntryStackCheck,
            Builtin,
            i32,
            ZoneLabelRef,
            *mut FunctionEntryStackCheck,
            Builtin,
            i32,
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleFunctionEntryStackCheck,
                *mut MaglevAssembler,
                ZoneLabelRef,
                *mut FunctionEntryStackCheck,
                Builtin,
                i32,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                *mut *mut FunctionEntryStackCheck,
                *mut Builtin,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                IntegerSequence0_1_2_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_2 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex)>,
        args: Register,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: *mut CheckedObjectToIndex,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterCheckedObjectToIndex::with_u(
                copy_for_deferred_ref::<Register>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_6),
                copy_for_deferred::<*mut CheckedObjectToIndex>(compilation_info, args_7),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref_2::<
            u8,
            u8,
            usize,
            *mut CheckedObjectToIndex,
            Register,
            Register,
            ZoneLabelRef,
            *mut CheckedObjectToIndex,
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleRegisterCheckedObjectToIndex,
                *mut MaglevAssembler,
                Register,
                Register,
                ZoneLabelRef,
                *mut CheckedObjectToIndex,
                *mut *mut MaglevAssembler,
                *mut Register,
                *mut Register,
                *mut ZoneLabelRef,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                IntegerSequence0_1_2_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_3 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<
            unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt),
        >,
        args: RegisterSnapshot,
        args_5: *mut MapCompare,
        args_6: *mut CheckMapsWithMigrationAndDeopt,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleMapCompare::with_u_map_compare(
                copy_for_deferred_value::<RegisterSnapshot>(compilation_info, args),
                &mut copy_for_deferred_ref_map_compare(compilation_info, args_5),
                copy_for_deferred::<*mut CheckMapsWithMigrationAndDeopt>(compilation_info, args_6),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_3_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_2(
            (*this).function,
            &mut tuple_cat_2(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_4 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<
            unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration),
        >,
        args: RegisterSnapshot,
        args_5: ZoneLabelRef,
        args_6: *mut MapCompare,
        args_7: *mut CheckMapsWithMigration,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRefMapCompare::with_u_move_map_compare(
                copy_for_deferred_ref::<RegisterSnapshot>(compilation_info, args),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_5),
                &mut copy_for_deferred_ref_map_compare(compilation_info, args_6),
                copy_for_deferred::<*mut CheckMapsWithMigration>(compilation_info, args_7),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_4_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_3(
            (*this).function,
            &mut tuple_cat_3(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_5 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
        args: RegisterSnapshot,
        args_5: ZoneLabelRef,
        args_6: Register,
        args_7: Register,
        args_8: *mut MigrateMapIfNeeded,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRefRegisterRegister_6::with_u(
                copy_for_deferred_ref::<RegisterSnapshot>(compilation_info, args),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_5),
                copy_for_deferred_ref::<Register>(compilation_info, args_6),
                copy_for_deferred_ref::<Register>(compilation_info, args_7),
                copy_for_deferred::<*mut MigrateMapIfNeeded>(compilation_info, args_8),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_5_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_tuple::<
            Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
            *mut TupleRegisterSnapshotRegisterMaglevAssembler_3,
            *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
            TupleRegisterSnapshotRegisterMaglevAssembler_3,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            (*this).function,
            &mut tuple_cat_maglev_assembler_tuple::<
                RegisterSnapshot,
                ZoneLabelRef,
                Register,
                Register,
                *mut MigrateMapIfNeeded,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_6 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>,
        args: Register,
        args_5: Register,
        args_6: *mut LoadContextSlot,
        args_7: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterZoneLabelRef::with_u(
                copy_for_deferred_ref::<Register>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred::<*mut LoadContextSlot>(compilation_info, args_6),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_7),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_6_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref_2::<u8, u8, *mut LoadContextSlot, usize, Register, Register, *mut LoadContextSlot, ZoneLabelRef>(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleRegisterZoneLabelRef,
                *mut MaglevAssembler,
                Register,
                Register,
                *mut LoadContextSlot,
                ZoneLabelRef,
                *mut *mut MaglevAssembler,
                *mut Register,
                *mut Register,
                *mut *mut LoadContextSlot,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                IntegerSequence0_1_2_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_7 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>,
        args: Register,
        args_5: Register,
        args_6: Register,
        args_7: RegisterSnapshot,
        args_8: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterRegisterSnapshotRegister::with_u(
                copy_for_deferred_ref::<Register>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<Register>(compilation_info, args_6),
                copy_for_deferred_value::<RegisterSnapshot>(compilation_info, args_7),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_8),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_7_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_tuple::<
            Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>,
            *mut TupleRegisterRegisterZoneLabelRef_2,
            *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>,
            TupleRegisterRegisterZoneLabelRef_2,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            (*this).function,
            &mut tuple_cat_maglev_assembler_tuple::<Register, Register, Register, RegisterSnapshot, ZoneLabelRef>(
                &mut make_tuple_14::<*mut MaglevAssembler>(masm),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_8 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>,
        args: *mut CheckValueEqualsString,
        args_5: ZoneLabelRef,
        args_6: DeoptimizeReason,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRefDeoptimizeReason::with_u(
                copy_for_deferred::<*mut CheckValueEqualsString>(compilation_info, args),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_5),
                copy_for_deferred::<DeoptimizeReason>(compilation_info, args_6),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_4::<
            Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>,
            *mut TupleCheckValueEqualsStringPtr,
            *mut Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>,
            TupleCheckValueEqualsStringPtr,
        >(
            (*this).function,
            &mut tuple_cat_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleZoneLabelRefDeoptimizeReason,
                *mut MaglevAssembler,
                *mut CheckValueEqualsString,
                ZoneLabelRef,
                DeoptimizeReason,
                *mut *mut MaglevAssembler,
                *mut *mut CheckValueEqualsString,
                *mut ZoneLabelRef,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                TupleZoneLabelRefDeoptimizeReason,
                IntegerSequence0_1_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_9 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<
            unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
        >,
        args: Register,
        args_5: Register,
        args_6: Register,
        args_7: Register,
        args_8: *mut StoreContextSlotWithWriteBarrier,
        args_9: ZoneLabelRef,
        args_10: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterRegisterZoneLabelRef::new_0(
                copy_for_deferred_ref::<Register>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<Register>(compilation_info, args_6),
                copy_for_deferred_ref::<Register>(compilation_info, args_7),
                copy_for_deferred::<*mut StoreContextSlotWithWriteBarrier>(compilation_info, args_8),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_9),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_10),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_9_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref::<u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, Register, Register, ZoneLabelRef>(
            (*this).function,
            &mut tuple_cat_maglev_assembler_register::<
                Register,
                Register,
                *mut StoreContextSlotWithWriteBarrier,
                ZoneLabelRef,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_10 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>,
        args: *mut CheckDerivedConstructResult,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::<*mut CheckDerivedConstructResult>::from_u_2(copy_for_deferred::<
                *mut CheckDerivedConstructResult,
            >(compilation_info, args)),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_10_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_2::<
            Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>,
            *mut tuple_2<*mut MaglevAssembler, *mut CheckDerivedConstructResult>,
            *mut Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>,
            tuple_2<*mut MaglevAssembler, *mut CheckDerivedConstructResult>,
            0,
            0,
            0,
            0,
            (),
            (),
        >(
            (*this).function,
            &mut tuple_cat_tuple_2::<
                *mut tuple<*mut MaglevAssembler>,
                *mut CheckDerivedConstructResult,
                *mut MaglevAssembler,
                *mut *mut MaglevAssembler,
                tuple<*mut MaglevAssembler>,
                tuple<*mut CheckDerivedConstructResult>,
                IntegerSequence0_3,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_11 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<
            unsafe fn(
                *mut MaglevAssembler,
                RegisterSnapshot,
                u8,
                u8,
                u8,
                u8,
                u8,
                *mut HasInPrototypeChain,
                usize,
                usize,
            ),
        >,
        args: RegisterSnapshot,
        args_5: Register,
        args_6: Register,
        args_7: Register,
        args_8: Register,
        args_9: Register,
        args_10: *mut HasInPrototypeChain,
        args_11: ZoneLabelRef,
        args_12: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterRegisterRegister::with_u(
                copy_for_deferred_value::<RegisterSnapshot>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<Register>(compilation_info, args_6),
                copy_for_deferred_ref::<Register>(compilation_info, args_7),
                copy_for_deferred_ref::<Register>(compilation_info, args_8),
                copy_for_deferred_ref::<Register>(compilation_info, args_9),
                copy_for_deferred::<*mut HasInPrototypeChain>(compilation_info, args_10),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_11),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_12),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_11_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn(
            (*this).function,
            &mut tuple_cat(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_12 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: Register,
        args_7: Register,
        args_8: *mut MaybeGrowFastElements,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterRegister_4::with_u(
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<Register>(compilation_info, args_6),
                copy_for_deferred_ref::<Register>(compilation_info, args_7),
                copy_for_deferred::<*mut MaybeGrowFastElements>(compilation_info, args_8),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_12_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_tuple::<
            Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements)>,
            *mut TupleZoneLabelRefRegisterRegister,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements)>,
            TupleZoneLabelRefRegisterRegister,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            (*this).function,
            &mut tuple_cat_maglev_assembler_tuple::<
                ZoneLabelRef,
                Register,
                Register,
                Register,
                *mut MaybeGrowFastElements,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_13 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber)>,
        args: Register,
        args_5: Register,
        args_6: Register,
        args_7: ZoneLabelRef,
        args_8: *mut Int32ToNumber,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterZoneLabelRefInt32ToNumber::with_u(
                copy_for_deferred_ref::<Register>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred::<Register>(compilation_info, args_6),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_7),
                copy_for_deferred::<*mut Int32ToNumber>(compilation_info, args_8),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_13_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_tuple::<
            Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber)>,
            *mut TupleRegisterRegisterInt32ToNumber,
            *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber)>,
            TupleRegisterRegisterInt32ToNumber,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            (*this).function,
            &mut tuple_cat_maglev_assembler_tuple::<Register, Register, Register, ZoneLabelRef, *mut Int32ToNumber>(
                &mut make_tuple_14::<*mut MaglevAssembler>(masm),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_14 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber)>,
        args: Register,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: *mut Uint32ToNumber,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterUint32ToNumber::with_u(
                copy_for_deferred_ref::<Register>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_6),
                copy_for_deferred::<*mut Uint32ToNumber>(compilation_info, args_7),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_14_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref_2::<u8, u8, usize, *mut Uint32ToNumber, Register, Register, ZoneLabelRef, *mut Uint32ToNumber>(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleRegisterUint32ToNumber,
                *mut MaglevAssembler,
                Register,
                Register,
                ZoneLabelRef,
                *mut Uint32ToNumber,
                *mut *mut MaglevAssembler,
                *mut Register,
                *mut Register,
                *mut ZoneLabelRef,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                IntegerSequence0_1_2_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_15 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber)>,
        args: Register,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: *mut IntPtrToNumber,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterIntPtrToNumber::with_u(
                copy_for_deferred_ref::<Register>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_6),
                copy_for_deferred::<*mut IntPtrToNumber>(compilation_info, args_7),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_15_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref_2::<u8, u8, usize, *mut IntPtrToNumber, Register, Register, ZoneLabelRef, *mut IntPtrToNumber>(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleRegisterIntPtrToNumber,
                *mut MaglevAssembler,
                Register,
                Register,
                ZoneLabelRef,
                *mut IntPtrToNumber,
                *mut *mut MaglevAssembler,
                *mut Register,
                *mut Register,
                *mut ZoneLabelRef,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                IntegerSequence0_1_2_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_16 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
        args: Register,
        args_5: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_2::<Register, ZoneLabelRef>::with_u(
                copy_for_deferred_ref::<Register>(compilation_info, args),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_5),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_16_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_3::<
            Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
            *mut TupleRegisterMaglevAssembler,
            *mut Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
            TupleRegisterMaglevAssembler,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple_2::<
                *mut tuple<*mut MaglevAssembler>,
                tuple_2<Register, ZoneLabelRef>,
                *mut MaglevAssembler,
                Register,
                ZoneLabelRef,
                *mut *mut MaglevAssembler,
                *mut Register,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                IntegerSequence0_1,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_17 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>,
        args: ObjectConversion,
        args_5: Register,
        args_6: Register,
        args_7: *mut ToNumberOrNumeric,
        args_8: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterToNumberOrNumeric::with_u(
                copy_for_deferred::<ObjectConversion>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<Register>(compilation_info, args_6),
                copy_for_deferred::<*mut ToNumberOrNumeric>(compilation_info, args_7),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_8),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_17_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_tuple::<
            Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>,
            *mut TupleObjectConversion,
            *mut Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>,
            TupleObjectConversion,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            (*this).function,
            &mut tuple_cat_maglev_assembler_tuple::<
                ObjectConversion,
                Register,
                Register,
                *mut ToNumberOrNumeric,
                ZoneLabelRef,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_18 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>,
        args: *mut ThrowReferenceErrorIfTdzHole,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::<*mut ThrowReferenceErrorIfTdzHole>::from_u_2(copy_for_deferred::<
                *mut ThrowReferenceErrorIfTdzHole,
            >(compilation_info, args)),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_18_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_2::<
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>,
            *mut tuple_2<*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole>,
            *mut Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>,
            tuple_2<*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole>,
            0,
            0,
            0,
            0,
            (),
            (),
        >(
            (*this).function,
            &mut tuple_cat_tuple_2::<
                *mut tuple<*mut MaglevAssembler>,
                *mut ThrowReferenceErrorIfTdzHole,
                *mut MaglevAssembler,
                *mut *mut MaglevAssembler,
                tuple<*mut MaglevAssembler>,
                tuple<*mut ThrowReferenceErrorIfTdzHole>,
                IntegerSequence0_3,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_19 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>,
        args: *mut ThrowSuperNotCalledIfTdzHole,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::<*mut ThrowSuperNotCalledIfTdzHole>::from_u_2(copy_for_deferred::<
                *mut ThrowSuperNotCalledIfTdzHole,
            >(compilation_info, args)),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_19_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_2::<
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>,
            *mut tuple_2<*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole>,
            *mut Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>,
            tuple_2<*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole>,
            0,
            0,
            0,
            0,
            (),
            (),
        >(
            (*this).function,
            &mut tuple_cat_tuple_2::<
                *mut tuple<*mut MaglevAssembler>,
                *mut ThrowSuperNotCalledIfTdzHole,
                *mut MaglevAssembler,
                *mut *mut MaglevAssembler,
                tuple<*mut MaglevAssembler>,
                tuple<*mut ThrowSuperNotCalledIfTdzHole>,
                IntegerSequence0_3,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_20 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>,
        args: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::<*mut ThrowSuperAlreadyCalledIfNotTdzHole>::from_u_2(copy_for_deferred::<
                *mut ThrowSuperAlreadyCalledIfNotTdzHole,
            >(compilation_info, args)),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_20_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_2::<
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>,
            *mut tuple_2<*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole>,
            *mut Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>,
            tuple_2<*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole>,
            0,
            0,
            0,
            0,
            (),
            (),
        >(
            (*this).function,
            &mut tuple_cat_tuple_2::<
                *mut tuple<*mut MaglevAssembler>,
                *mut ThrowSuperAlreadyCalledIfNotTdzHole,
                *mut MaglevAssembler,
                *mut *mut MaglevAssembler,
                tuple<*mut MaglevAssembler>,
                tuple<*mut ThrowSuperAlreadyCalledIfNotTdzHole>,
                IntegerSequence0_3,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_21 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>,
        args: *mut ThrowIfNotCallable,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::<*mut ThrowIfNotCallable>::from_u_2(copy_for_deferred::<*mut ThrowIfNotCallable>(
                compilation_info,
                args,
            )),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_21_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_2::<
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>,
            *mut tuple_2<*mut MaglevAssembler, *mut ThrowIfNotCallable>,
            *mut Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>,
            tuple_2<*mut MaglevAssembler, *mut ThrowIfNotCallable>,
            0,
            0,
            0,
            0,
            (),
            (),
        >(
            (*this).function,
            &mut tuple_cat_tuple_2::<
                *mut tuple<*mut MaglevAssembler>,
                *mut ThrowIfNotCallable,
                *mut MaglevAssembler,
                *mut *mut MaglevAssembler,
                tuple<*mut MaglevAssembler>,
                tuple<*mut ThrowIfNotCallable>,
                IntegerSequence0_3,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_22 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>,
        args: *mut ThrowIfNotSuperConstructor,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::<*mut ThrowIfNotSuperConstructor>::from_u_2(copy_for_deferred::<
                *mut ThrowIfNotSuperConstructor,
            >(compilation_info, args)),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_22_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_2::<
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>,
            *mut tuple_2<*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor>,
            *mut Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>,
            tuple_2<*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor>,
            0,
            0,
            0,
            0,
            (),
            (),
        >(
            (*this).function,
            &mut tuple_cat_tuple_2::<
                *mut tuple<*mut MaglevAssembler>,
                *mut ThrowIfNotSuperConstructor,
                *mut MaglevAssembler,
                *mut *mut MaglevAssembler,
                tuple<*mut MaglevAssembler>,
                tuple<*mut ThrowIfNotSuperConstructor>,
                IntegerSequence0_3,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_23 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>,
        args: ZoneLabelRef,
        args_5: *mut CheckedInternalizedString,
        args_6: Register,
        args_7: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleCheckedInternalizedString::with_u(
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred::<*mut CheckedInternalizedString>(compilation_info, args_5),
                copy_for_deferred_ref::<Register>(compilation_info, args_6),
                copy_for_deferred_ref::<Register>(compilation_info, args_7),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_23_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref_2::<
            usize,
            *mut CheckedInternalizedString,
            u8,
            u8,
            ZoneLabelRef,
            *mut CheckedInternalizedString,
            Register,
            Register,
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleCheckedInternalizedString,
                *mut MaglevAssembler,
                ZoneLabelRef,
                *mut CheckedInternalizedString,
                Register,
                Register,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                *mut *mut CheckedInternalizedString,
                *mut Register,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                IntegerSequence0_1_2_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateTransitionElementsKindClosure {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
        args: Register,
        args_5: Register,
        args_6: RegisterSnapshot,
        args_7: MapRef,
        args_8: bool,
        args_9: ZoneLabelRef,
        args_10: optional<Register>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterMapRef::new_0(
                copy_for_deferred_ref::<Register>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_value::<RegisterSnapshot>(compilation_info, args_6),
                copy_for_deferred_value::<MapRef>(compilation_info, args_7),
                copy_for_deferred_ref::<bool>(compilation_info, args_8),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_9),
                copy_for_deferred_ref::<optional<Register>>(compilation_info, args_10),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_TRANSITION_ELEMENTS_KIND_CLOSURE_2_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref::<RegisterSnapshot, usize, bool, u16, RegisterSnapshot, MapRef, optional<Register>>(
            (*this).function,
            &mut tuple_cat_maglev_assembler_register::<RegisterSnapshot, MapRef, bool, optional<Register>>(
                &mut make_tuple_14::<*mut MaglevAssembler>(masm),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImplGenerateTransitionElementsKindClosure_2 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
        args: Register,
        args_5: Register,
        args_6: RegisterSnapshot,
        args_7: MapRef,
        args_8: bool,
        args_9: ZoneLabelRef,
        args_10: optional<Register>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterMapRef::new_0(
                copy_for_deferred_ref::<Register>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_value::<RegisterSnapshot>(compilation_info, args_6),
                copy_for_deferred_value::<MapRef>(compilation_info, args_7),
                copy_for_deferred_ref::<bool>(compilation_info, args_8),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_9),
                copy_for_deferred_ref::<optional<Register>>(compilation_info, args_10),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_TRANSITION_ELEMENTS_KIND_CLOSURE_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref::<RegisterSnapshot, usize, bool, u16, RegisterSnapshot, MapRef, optional<Register>>(
            (*this).function,
            &mut tuple_cat_maglev_assembler_register::<RegisterSnapshot, MapRef, bool, optional<Register>>(
                &mut make_tuple_14::<*mut MaglevAssembler>(masm),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_24 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>,
        args: ZoneLabelRef,
        args_5: *mut HandleNoHeapWritesInterrupt,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_2::<ZoneLabelRef, *mut Node>::with_u_zone_label_ref(
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred::<*mut HandleNoHeapWritesInterrupt>(compilation_info, args_5),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_24_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_3::<
            Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>,
            *mut TupleZoneLabelRefNode,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>,
            TupleZoneLabelRefNode,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple_2::<
                *mut tuple<*mut MaglevAssembler>,
                tuple_2<ZoneLabelRef, *mut Node>,
                *mut MaglevAssembler,
                ZoneLabelRef,
                *mut Node,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                IntegerSequence0_1,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplJumpIfUndefinedNanClosure {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
        args: XMMRegister,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterZoneLabelRef_3::with_u(
                copy_for_deferred_ref::<XMMRegister>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_6),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_7),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_JUMP_IF_UNDEFINED_NAN_CLOSURE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref_2::<u8, u8, usize, usize, XMMRegister, Register, ZoneLabelRef, ZoneLabelRef>(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleRegisterZoneLabelRef_3,
                *mut MaglevAssembler,
                XMMRegister,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
                *mut *mut MaglevAssembler,
                *mut XMMRegister,
                *mut Register,
                *mut ZoneLabelRef,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                IntegerSequence0_1_2_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplJumpIfHoleNanClosure {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
        args: XMMRegister,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterZoneLabelRef_3::with_u(
                copy_for_deferred_ref::<XMMRegister>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_6),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_7),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_JUMP_IF_HOLE_NAN_CLOSURE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref_2::<u8, u8, usize, usize, XMMRegister, Register, ZoneLabelRef, ZoneLabelRef>(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleRegisterZoneLabelRef_3,
                *mut MaglevAssembler,
                XMMRegister,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
                *mut *mut MaglevAssembler,
                *mut XMMRegister,
                *mut Register,
                *mut ZoneLabelRef,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                IntegerSequence0_1_2_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplStringFromCharCodeClosure {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>,
        args: RegisterSnapshot,
        args_5: ZoneLabelRef,
        args_6: Register,
        args_7: Register,
        args_8: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRefRegisterRegister_5::with_u(
                copy_for_deferred_ref::<RegisterSnapshot>(compilation_info, args),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_5),
                copy_for_deferred_ref::<Register>(compilation_info, args_6),
                copy_for_deferred_ref::<Register>(compilation_info, args_7),
                copy_for_deferred_ref::<Register>(compilation_info, args_8),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_STRING_FROM_CHAR_CODE_CLOSURE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_tuple::<
            Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>,
            *mut TupleRegisterSnapshotRegisterMaglevAssembler_2,
            *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>,
            TupleRegisterSnapshotRegisterMaglevAssembler_2,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            (*this).function,
            &mut tuple_cat_maglev_assembler_tuple::<RegisterSnapshot, ZoneLabelRef, Register, Register, Register>(
                &mut make_tuple_14::<*mut MaglevAssembler>(masm),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImplStringCharCodeOrCodePointAtClosure {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>,
        args: BuiltinStringPrototypeCharCodeOrCodePointAtMode,
        args_5: RegisterSnapshot,
        args_6: ZoneLabelRef,
        args_7: Register,
        args_8: Register,
        args_9: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterSnapshotRegisterBuiltinStringPrototypeCharCodeOrCodePointAtMode::new_0(
                copy_for_deferred_ref::<BuiltinStringPrototypeCharCodeOrCodePointAtMode>(compilation_info, args),
                copy_for_deferred_ref::<RegisterSnapshot>(compilation_info, args_5),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_6),
                copy_for_deferred_ref::<Register>(compilation_info, args_7),
                copy_for_deferred_ref::<Register>(compilation_info, args_8),
                copy_for_deferred_ref::<Register>(compilation_info, args_9),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const DEFERRED_CODE_INFO_IMPL_STRING_CHAR_CODE_OR_CODE_POINT_AT_CLOSURE_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_tuple_2::<
            Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>,
            *mut TupleBuiltinStringPrototypeCharCodeOrCodePointAtMode,
            *mut Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>,
            TupleBuiltinStringPrototypeCharCodeOrCodePointAtMode,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            (*this).function,
            &mut tuple_cat_maglev_assembler_tuple_2::<
                BuiltinStringPrototypeCharCodeOrCodePointAtMode,
                RegisterSnapshot,
                ZoneLabelRef,
                Register,
                Register,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplTruncateDoubleToInt32Closure {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>,
        args: XMMRegister,
        args_5: Register,
        args_6: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterXMMRegister::with_u(
                copy_for_deferred_ref::<XMMRegister>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_6),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_TRUNCATE_DOUBLE_TO_INT32_CLOSURE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_4::<
            Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>,
            *mut TupleXMMRegister,
            *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>,
            TupleXMMRegister,
        >(
            (*this).function,
            &mut tuple_cat_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleRegisterXMMRegister,
                *mut MaglevAssembler,
                XMMRegister,
                Register,
                ZoneLabelRef,
                *mut *mut MaglevAssembler,
                *mut XMMRegister,
                *mut Register,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                TupleRegisterXMMRegister,
                IntegerSequence0_1_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_25 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)>,
        args: ZoneLabelRef,
        args_5: *mut LoadDictionaryField,
        args_6: Register,
        args_7: Register,
        args_8: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleLoadDictionaryField::with_u(
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred::<*mut LoadDictionaryField>(compilation_info, args_5),
                copy_for_deferred_ref::<Register>(compilation_info, args_6),
                copy_for_deferred_ref::<Register>(compilation_info, args_7),
                copy_for_deferred_ref::<Register>(compilation_info, args_8),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_25_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_tuple::<
            Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)>,
            *mut TupleZoneLabelRefLoadDictionaryField,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)>,
            TupleZoneLabelRefLoadDictionaryField,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            (*this).function,
            &mut tuple_cat_maglev_assembler_tuple::<ZoneLabelRef, *mut LoadDictionaryField, Register, Register, Register>(
                &mut make_tuple_14::<*mut MaglevAssembler>(masm),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_26 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>,
        args: ZoneLabelRef,
        args_5: ZoneLabelRef,
        args_6: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRefRegister::with_u(
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_5),
                copy_for_deferred_ref::<Register>(compilation_info, args_6),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_26_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_4::<
            Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>,
            *mut TupleZoneLabelRefZoneLabelRefMaglevAssembler,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>,
            TupleZoneLabelRefZoneLabelRefMaglevAssembler,
        >(
            (*this).function,
            &mut tuple_cat_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleZoneLabelRefRegister,
                *mut MaglevAssembler,
                ZoneLabelRef,
                ZoneLabelRef,
                Register,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                *mut ZoneLabelRef,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                TupleZoneLabelRefRegister,
                IntegerSequence0_1_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_27 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: *mut Int32ModulusWithOverflow,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterZoneLabelRef_6::with_u(
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred::<*mut Int32ModulusWithOverflow>(compilation_info, args_6),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_27_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_4::<
            Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>,
            *mut TupleZoneLabelRefRegisterInt32ModulusWithOverflow,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>,
            TupleZoneLabelRefRegisterInt32ModulusWithOverflow,
        >(
            (*this).function,
            &mut tuple_cat_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleRegisterZoneLabelRef_6,
                *mut MaglevAssembler,
                ZoneLabelRef,
                Register,
                *mut Int32ModulusWithOverflow,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                *mut Register,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                TupleRegisterZoneLabelRef_6,
                IntegerSequence0_1_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_28 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: Register,
        args_7: *mut Int32ModulusWithOverflow,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterInt32ModulusWithOverflow::with_u(
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred_ref::<Register>(compilation_info, args_6),
                copy_for_deferred::<*mut Int32ModulusWithOverflow>(compilation_info, args_7),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_28_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref_2::<
            usize,
            u8,
            u8,
            *mut Int32ModulusWithOverflow,
            ZoneLabelRef,
            Register,
            Register,
            *mut Int32ModulusWithOverflow,
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleRegisterInt32ModulusWithOverflow,
                *mut MaglevAssembler,
                ZoneLabelRef,
                Register,
                Register,
                *mut Int32ModulusWithOverflow,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                *mut Register,
                *mut Register,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                IntegerSequence0_1_2_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplGenerateCodeClosure_29 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: *mut Int32DivideWithOverflow,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterZoneLabelRef_5::with_u(
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred::<*mut Int32DivideWithOverflow>(compilation_info, args_6),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_29_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_4::<
            Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>,
            *mut TupleZoneLabelRefRegisterInt32DivideWithOverflow,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>,
            TupleZoneLabelRefRegisterInt32DivideWithOverflow,
        >(
            (*this).function,
            &mut tuple_cat_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleRegisterZoneLabelRef_5,
                *mut MaglevAssembler,
                ZoneLabelRef,
                Register,
                *mut Int32DivideWithOverflow,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                *mut Register,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                TupleRegisterZoneLabelRef_5,
                IntegerSequence0_1_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplFn {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
        args: RegisterSnapshot,
        args_5: Register,
        args_6: Builtin,
        args_7: i32,
        args_8: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterI32::with_u(
                copy_for_deferred_ref::<RegisterSnapshot>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred::<Builtin>(compilation_info, args_6),
                copy_for_deferred_ref::<i32>(compilation_info, args_7),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_8),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const DEFERRED_CODE_INFO_IMPL_FN_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_tuple::<
            Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
            *mut TupleRegisterSnapshotBuiltinI32,
            *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
            TupleRegisterSnapshotBuiltinI32,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            (*this).function,
            &mut tuple_cat_maglev_assembler_tuple::<RegisterSnapshot, Register, Builtin, i32, ZoneLabelRef>(
                &mut make_tuple_14::<*mut MaglevAssembler>(masm),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImplFn_2 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
        args: RegisterSnapshot,
        args_5: Register,
        args_6: Builtin,
        args_7: Register,
        args_8: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterRegister_3::with_u(
                copy_for_deferred_ref::<RegisterSnapshot>(compilation_info, args),
                copy_for_deferred_ref::<Register>(compilation_info, args_5),
                copy_for_deferred::<Builtin>(compilation_info, args_6),
                copy_for_deferred_ref::<Register>(compilation_info, args_7),
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args_8),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const DEFERRED_CODE_INFO_IMPL_FN_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_tuple::<
            Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
            *mut TupleRegisterSnapshotBuiltinRegister,
            *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
            TupleRegisterSnapshotBuiltinRegister,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            (*this).function,
            &mut tuple_cat_maglev_assembler_tuple::<RegisterSnapshot, Register, Builtin, Register, ZoneLabelRef>(
                &mut make_tuple_14::<*mut MaglevAssembler>(masm),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImplFn_3 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
        args: ZoneLabelRef,
        args_5: *mut Node,
        args_6: ReduceInterruptBudgetType,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleNodePtrZoneLabelRef::with_u(
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_ref::<*mut Node>(compilation_info, args_5),
                copy_for_deferred_ref::<ReduceInterruptBudgetType>(compilation_info, args_6),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const DEFERRED_CODE_INFO_IMPL_FN_3_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_4::<
            Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
            *mut TupleZoneLabelRefNodeReduceInterruptBudgetType,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
            TupleZoneLabelRefNodeReduceInterruptBudgetType,
        >(
            (*this).function,
            &mut tuple_cat_tuple::<
                *mut tuple<*mut MaglevAssembler>,
                TupleNodePtrZoneLabelRef,
                *mut MaglevAssembler,
                ZoneLabelRef,
                *mut Node,
                ReduceInterruptBudgetType,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                *mut *mut Node,
                IntegerSequence0_3,
                tuple<*mut MaglevAssembler>,
                TupleNodePtrZoneLabelRef,
                IntegerSequence0_1_2,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

impl DeferredCodeInfoImplFn_4 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
        args: ZoneLabelRef,
        args_5: *mut ReduceInterruptBudgetForLoop,
        args_6: Register,
        args_7: Register,
        args_8: FeedbackSlot,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleReduceInterruptBudgetForLoop::with_u(
                copy_for_deferred_ref::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_ref::<*mut ReduceInterruptBudgetForLoop>(compilation_info, args_5),
                copy_for_deferred_ref::<Register>(compilation_info, args_6),
                copy_for_deferred_ref::<Register>(compilation_info, args_7),
                copy_for_deferred_ref::<FeedbackSlot>(compilation_info, args_8),
            ),
            deferred_scratch,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const DEFERRED_CODE_INFO_IMPL_FN_4_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_tuple::<
            Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
            *mut TupleZoneLabelRefReduceInterruptBudgetForLoop,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
            TupleZoneLabelRefReduceInterruptBudgetForLoop,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            (*this).function,
            &mut tuple_cat_maglev_assembler_tuple::<
                ZoneLabelRef,
                *mut ReduceInterruptBudgetForLoop,
                Register,
                Register,
                FeedbackSlot,
            >(&mut make_tuple_14::<*mut MaglevAssembler>(masm), &raw mut (*this).args),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCodeInfoImpl<Function, T, U> {
    pub generate: unsafe fn(*mut DeferredCodeInfoImpl_2<Function, T, U>, *mut MaglevAssembler),
    pub _of: std::marker::PhantomData<Function>,
}

pub type DeferredCodeInfoImplVtableEnsureWritableFastElementsClosure = DeferredCodeInfoImpl<
    EnsureWritableFastElementsClosure,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot),
    TupleRegisterRegisterSnapshotZoneLabelRef,
>;

pub static DEFERRED_CODE_INFO_IMPL_ENSURE_WRITABLE_FAST_ELEMENTS_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableEnsureWritableFastElementsClosure>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableEnsureWritableFastElementsClosure {
        generate: DeferredCodeInfoImplEnsureWritableFastElementsClosure::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableToBooleanClosure = DeferredCodeInfoImpl<
    MaglevAssemblerToBooleanClosure,
    unsafe fn(*mut MaglevAssembler, u8, usize, usize),
    TupleZoneLabelRefZoneLabelRefRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_TO_BOOLEAN_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableToBooleanClosure>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableToBooleanClosure {
        generate: DeferredCodeInfoImplToBooleanClosure::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableToBooleanClosure_2 = DeferredCodeInfoImpl<
    MaglevAssemblerToBooleanClosure_2,
    unsafe fn(*mut MaglevAssembler, u8, usize, usize),
    TupleZoneLabelRefZoneLabelRefRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_TO_BOOLEAN_CLOSURE_2_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableToBooleanClosure_2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableToBooleanClosure_2 {
        generate: DeferredCodeInfoImplToBooleanClosure_2::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableToBooleanClosure_3 = DeferredCodeInfoImpl<
    MaglevAssemblerToBooleanClosure_3,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize),
    TupleRegisterZoneLabelRef_2,
>;

pub static DEFERRED_CODE_INFO_IMPL_TO_BOOLEAN_CLOSURE_3_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableToBooleanClosure_3>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableToBooleanClosure_3 {
        generate: DeferredCodeInfoImplToBooleanClosure_3::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableCheckAndEmitDeferredWriteBarrierClosure = DeferredCodeInfoImpl<
    CheckAndEmitDeferredWriteBarrierClosure<{ MaglevAssemblerStoreMode::Field as u32 }>,
    unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32),
    TupleRegisterRegisterValueIsCompressed,
>;

pub type DeferredCodeInfoImplVtableCheckAndEmitDeferredWriteBarrierClosure_2 = DeferredCodeInfoImpl<
    CheckAndEmitDeferredWriteBarrierClosure<{ MaglevAssemblerStoreMode::FixedArrayElement as u32 }>,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32),
    TupleRegisterRegisterValueIsCompressed_2,
>;

pub static DEFERRED_CODE_INFO_IMPL_CHECK_AND_EMIT_DEFERRED_WRITE_BARRIER_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableCheckAndEmitDeferredWriteBarrierClosure>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableCheckAndEmitDeferredWriteBarrierClosure {
        generate: DeferredCodeInfoImplCheckAndEmitDeferredWriteBarrierClosure::generate,
        _of: std::marker::PhantomData,
    },
},));

pub static DEFERRED_CODE_INFO_IMPL_CHECK_AND_EMIT_DEFERRED_WRITE_BARRIER_CLOSURE_2_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableCheckAndEmitDeferredWriteBarrierClosure_2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableCheckAndEmitDeferredWriteBarrierClosure_2 {
        generate: DeferredCodeInfoImplCheckAndEmitDeferredWriteBarrierClosure_2::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableCheckAndEmitDeferredTrustedPointerWriteBarrierClosure = DeferredCodeInfoImpl<
    CheckAndEmitDeferredTrustedPointerWriteBarrierClosure,
    unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag),
    TupleRegisterRegisterTrustedPointerTag,
>;

pub static DEFERRED_CODE_INFO_IMPL_CHECK_AND_EMIT_DEFERRED_TRUSTED_POINTER_WRITE_BARRIER_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableCheckAndEmitDeferredTrustedPointerWriteBarrierClosure>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableCheckAndEmitDeferredTrustedPointerWriteBarrierClosure {
        generate: DeferredCodeInfoImplCheckAndEmitDeferredTrustedPointerWriteBarrierClosure::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure = DeferredCodeInfoImpl<
    FunctionEntryStackCheckGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32),
    TupleFunctionEntryStackCheck,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure {
        generate: DeferredCodeInfoImplGenerateCodeClosure::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_2 = DeferredCodeInfoImpl<
    CheckedObjectToIndexGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex),
    TupleRegisterCheckedObjectToIndex,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_2_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_2 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_2::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_3 = DeferredCodeInfoImpl<
    CheckMapsWithMigrationAndDeoptGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt),
    TupleMapCompare,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_3_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_3>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_3 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_3::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_4 = DeferredCodeInfoImpl<
    CheckMapsWithMigrationGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration),
    TupleZoneLabelRefMapCompare,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_4_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_4>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_4 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_4::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_5 = DeferredCodeInfoImpl<
    MigrateMapIfNeededGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded),
    TupleZoneLabelRefRegisterRegister_6,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_5_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_5>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_5 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_5::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_6 = DeferredCodeInfoImpl<
    LoadContextSlotGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize),
    TupleRegisterZoneLabelRef,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_6_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_6>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_6 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_6::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_7 = DeferredCodeInfoImpl<
    LoadTaggedFieldByFieldIndexGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize),
    TupleRegisterRegisterSnapshotRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_7_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_7>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_7 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_7::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_8 = DeferredCodeInfoImpl<
    CheckValueEqualsStringGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8),
    TupleZoneLabelRefDeoptimizeReason,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_8_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_8>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_8 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_8::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_9 = DeferredCodeInfoImpl<
    StoreContextSlotWithWriteBarrierGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
    TupleRegisterRegisterZoneLabelRef,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_9_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_9>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_9 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_9::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_10 = DeferredCodeInfoImpl<
    CheckDerivedConstructResultGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult),
    tuple<*mut CheckDerivedConstructResult>,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_10_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_10>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_10 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_10::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_11 = DeferredCodeInfoImpl<
    HasInPrototypeChainGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    TupleRegisterRegisterRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_11_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_11>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_11 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_11::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_12 = DeferredCodeInfoImpl<
    MaybeGrowFastElementsGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements),
    TupleRegisterRegister_4,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_12_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_12>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_12 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_12::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_13 = DeferredCodeInfoImpl<
    Int32ToNumberGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber),
    TupleRegisterZoneLabelRefInt32ToNumber,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_13_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_13>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_13 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_13::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_14 = DeferredCodeInfoImpl<
    Uint32ToNumberGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber),
    TupleRegisterUint32ToNumber,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_14_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_14>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_14 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_14::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_15 = DeferredCodeInfoImpl<
    IntPtrToNumberGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber),
    TupleRegisterIntPtrToNumber,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_15_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_15>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_15 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_15::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_16 = DeferredCodeInfoImpl<
    HoleyFloat64ToTaggedGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, usize),
    tuple_2<Register, ZoneLabelRef>,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_16_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_16>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_16 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_16::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_17 = DeferredCodeInfoImpl<
    ToNumberOrNumericGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize),
    TupleRegisterToNumberOrNumeric,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_17_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_17>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_17 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_17::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_18 = DeferredCodeInfoImpl<
    ThrowReferenceErrorIfTdzHoleGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole),
    tuple<*mut ThrowReferenceErrorIfTdzHole>,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_18_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_18>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_18 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_18::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_19 = DeferredCodeInfoImpl<
    ThrowSuperNotCalledIfTdzHoleGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole),
    tuple<*mut ThrowSuperNotCalledIfTdzHole>,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_19_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_19>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_19 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_19::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_20 = DeferredCodeInfoImpl<
    ThrowSuperAlreadyCalledIfNotTdzHoleGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole),
    tuple<*mut ThrowSuperAlreadyCalledIfNotTdzHole>,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_20_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_20>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_20 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_20::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_21 = DeferredCodeInfoImpl<
    ThrowIfNotCallableGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable),
    tuple<*mut ThrowIfNotCallable>,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_21_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_21>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_21 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_21::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_22 = DeferredCodeInfoImpl<
    ThrowIfNotSuperConstructorGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor),
    tuple<*mut ThrowIfNotSuperConstructor>,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_22_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_22>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_22 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_22::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_23 = DeferredCodeInfoImpl<
    CheckedInternalizedStringGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8),
    TupleCheckedInternalizedString,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_23_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_23>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_23 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_23::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateTransitionElementsKindClosure = DeferredCodeInfoImpl<
    GenerateTransitionElementsKindClosure<TransitionElementsKindOrCheckMap>,
    unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16),
    TupleRegisterMapRef,
>;

pub type DeferredCodeInfoImplVtableGenerateTransitionElementsKindClosure_2 = DeferredCodeInfoImpl<
    GenerateTransitionElementsKindClosure<TransitionElementsKind>,
    unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16),
    TupleRegisterMapRef,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_TRANSITION_ELEMENTS_KIND_CLOSURE_2_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateTransitionElementsKindClosure>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateTransitionElementsKindClosure {
        generate: DeferredCodeInfoImplGenerateTransitionElementsKindClosure::generate,
        _of: std::marker::PhantomData,
    },
},));

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_TRANSITION_ELEMENTS_KIND_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateTransitionElementsKindClosure_2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateTransitionElementsKindClosure_2 {
        generate: DeferredCodeInfoImplGenerateTransitionElementsKindClosure_2::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_24 = DeferredCodeInfoImpl<
    HandleNoHeapWritesInterruptGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, usize, *mut Node),
    tuple_2<ZoneLabelRef, *mut Node>,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_24_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_24>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_24 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_24::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableJumpIfUndefinedNanClosure = DeferredCodeInfoImpl<
    JumpIfUndefinedNanClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize),
    TupleRegisterZoneLabelRef_3,
>;

pub static DEFERRED_CODE_INFO_IMPL_JUMP_IF_UNDEFINED_NAN_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableJumpIfUndefinedNanClosure>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableJumpIfUndefinedNanClosure {
        generate: DeferredCodeInfoImplJumpIfUndefinedNanClosure::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableJumpIfHoleNanClosure = DeferredCodeInfoImpl<
    JumpIfHoleNanClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize),
    TupleRegisterZoneLabelRef_3,
>;

pub static DEFERRED_CODE_INFO_IMPL_JUMP_IF_HOLE_NAN_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableJumpIfHoleNanClosure>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableJumpIfHoleNanClosure {
        generate: DeferredCodeInfoImplJumpIfHoleNanClosure::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableStringFromCharCodeClosure = DeferredCodeInfoImpl<
    StringFromCharCodeClosure,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8),
    TupleZoneLabelRefRegisterRegister_5,
>;

pub static DEFERRED_CODE_INFO_IMPL_STRING_FROM_CHAR_CODE_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableStringFromCharCodeClosure>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableStringFromCharCodeClosure {
        generate: DeferredCodeInfoImplStringFromCharCodeClosure::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableStringCharCodeOrCodePointAtClosure = DeferredCodeInfoImpl<
    StringCharCodeOrCodePointAtClosure,
    unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8),
    TupleRegisterSnapshotRegisterBuiltinStringPrototypeCharCodeOrCodePointAtMode,
>;

pub static DEFERRED_CODE_INFO_IMPL_STRING_CHAR_CODE_OR_CODE_POINT_AT_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableStringCharCodeOrCodePointAtClosure>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableStringCharCodeOrCodePointAtClosure {
        generate: DeferredCodeInfoImplStringCharCodeOrCodePointAtClosure::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableTruncateDoubleToInt32Closure = DeferredCodeInfoImpl<
    TruncateDoubleToInt32Closure,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize),
    TupleRegisterXMMRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_TRUNCATE_DOUBLE_TO_INT32_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableTruncateDoubleToInt32Closure>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableTruncateDoubleToInt32Closure {
        generate: DeferredCodeInfoImplTruncateDoubleToInt32Closure::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_25 = DeferredCodeInfoImpl<
    LoadDictionaryFieldGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8),
    TupleLoadDictionaryField,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_25_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_25>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_25 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_25::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_26 = DeferredCodeInfoImpl<
    Int32DivideGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, usize, usize, u8),
    TupleZoneLabelRefRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_26_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_26>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_26 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_26::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_27 = DeferredCodeInfoImpl<
    Int32ModulusWithOverflowGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow),
    TupleRegisterZoneLabelRef_6,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_27_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_27>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_27 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_27::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_28 = DeferredCodeInfoImpl<
    Int32ModulusWithOverflowGenerateCodeClosure_2,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow),
    TupleRegisterInt32ModulusWithOverflow,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_28_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_28>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_28 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_28::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableGenerateCodeClosure_29 = DeferredCodeInfoImpl<
    Int32DivideWithOverflowGenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow),
    TupleRegisterZoneLabelRef_5,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_29_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure_29>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure_29 {
        generate: DeferredCodeInfoImplGenerateCodeClosure_29::generate,
        _of: std::marker::PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableFn = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize),
    TupleRegisterI32,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtableFn {
            generate: DeferredCodeInfoImplFn::generate,
            _of: std::marker::PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_2 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize),
    TupleRegisterRegister_3,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_2_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_2 {
            generate: DeferredCodeInfoImplFn_2::generate,
            _of: std::marker::PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_3 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32),
    TupleNodePtrZoneLabelRef,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_3_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_3>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_3 {
            generate: DeferredCodeInfoImplFn_3::generate,
            _of: std::marker::PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_4 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32),
    TupleReduceInterruptBudgetForLoop,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_4_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_4>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_4 {
            generate: DeferredCodeInfoImplFn_4::generate,
            _of: std::marker::PhantomData,
        },
    },));

pub trait New<T, U, V, W, X, Y, Z, T2, InArgs0, InArgs1, InArgs2, InArgs3>: Sized {
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, T, U, V, W)>,
        args: X,
        args_5: Y,
        args_6: Z,
        args_7: T2,
    ) -> Self;
}

pub trait New_2<T, U, V, W, X, Y, InArgs0, InArgs1, InArgs2>: Sized {
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, T, U, V)>,
        args: W,
        args_5: X,
        args_6: Y,
    ) -> Self;
}

pub trait New_5<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, InArgs0, InArgs1, InArgs2, InArgs4, InArgs5>: Sized {
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, T, U, V, u8, W, X)>,
        args: Y,
        args_5: Z,
        args_6: T2,
        args_7: Register,
        args_8: T2_2,
        args_9: T2_3,
    ) -> Self;
}

pub trait New_3<T, U, V, W, X, Y, Z, T2, InArgs0, InArgs1, InArgs2, InArgs3, InArgs4>: Sized {
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, T, U, u8, V, W)>,
        args: X,
        args_5: Y,
        args_6: Register,
        args_7: Z,
        args_8: T2,
    ) -> Self;
}

pub trait New_4<T>: Sized {
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut T)>,
        args: *mut T,
    ) -> Self;
}

pub trait New_8<T, U, V, W, InArgs0, InArgs1>: Sized {
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, T, U)>,
        args: V,
        args_5: W,
    ) -> Self;
}

pub trait New_7: Sized {
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
        args: Register,
        args_5: Register,
        args_6: RegisterSnapshot,
        args_7: MapRef,
        args_8: bool,
        args_9: ZoneLabelRef,
        args_10: optional<Register>,
    ) -> Self;
}

pub trait New_6<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, InArgs0, InArgs1, InArgs2, InArgs3, InArgs4>: Sized {
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, T, U, V, W, X)>,
        args: Y,
        args_5: Z,
        args_6: T2,
        args_7: T2_2,
        args_8: T2_3,
    ) -> Self;
}

impl
    New<
        usize,
        u8,
        u8,
        RegisterSnapshot,
        ZoneLabelRef,
        Register,
        Register,
        RegisterSnapshot,
        *mut ZoneLabelRef,
        *mut Register,
        *mut Register,
        *mut RegisterSnapshot,
    > for DeferredCodeInfoImplEnsureWritableFastElementsClosure
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: Register,
        args_7: RegisterSnapshot,
    ) -> Self {
        DeferredCodeInfoImplEnsureWritableFastElementsClosure::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
        )
    }
}

impl New_2<u8, usize, usize, Register, ZoneLabelRef, ZoneLabelRef, *mut Register, *mut ZoneLabelRef, *mut ZoneLabelRef>
    for DeferredCodeInfoImplToBooleanClosure
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
        args: Register,
        args_5: ZoneLabelRef,
        args_6: ZoneLabelRef,
    ) -> Self {
        DeferredCodeInfoImplToBooleanClosure::new(compilation_info, deferred_scratch, function, args, args_5, args_6)
    }
}

impl New_2<u8, usize, usize, Register, ZoneLabelRef, ZoneLabelRef, *mut Register, *mut ZoneLabelRef, *mut ZoneLabelRef>
    for DeferredCodeInfoImplToBooleanClosure_2
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
        args: Register,
        args_5: ZoneLabelRef,
        args_6: ZoneLabelRef,
    ) -> Self {
        DeferredCodeInfoImplToBooleanClosure_2::new(compilation_info, deferred_scratch, function, args, args_5, args_6)
    }
}

impl
    New<
        u8,
        u8,
        usize,
        usize,
        Register,
        Register,
        ZoneLabelRef,
        ZoneLabelRef,
        *mut Register,
        *mut Register,
        *mut ZoneLabelRef,
        *mut ZoneLabelRef,
    > for DeferredCodeInfoImplToBooleanClosure_3
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
        args: Register,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: ZoneLabelRef,
    ) -> Self {
        DeferredCodeInfoImplToBooleanClosure_3::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
        )
    }
}

impl
    New_5<
        usize,
        u8,
        i32,
        RegisterSnapshot,
        u32,
        ZoneLabelRef,
        Register,
        i32,
        RegisterSnapshot,
        ValueIsCompressed,
        *mut ZoneLabelRef,
        *mut Register,
        *mut i32,
        *mut RegisterSnapshot,
        *mut ValueIsCompressed,
    > for DeferredCodeInfoImplCheckAndEmitDeferredWriteBarrierClosure
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: i32,
        args_7: Register,
        args_8: RegisterSnapshot,
        args_9: ValueIsCompressed,
    ) -> Self {
        DeferredCodeInfoImplCheckAndEmitDeferredWriteBarrierClosure::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        )
    }
}

impl
    New_5<
        usize,
        u8,
        u8,
        RegisterSnapshot,
        u32,
        ZoneLabelRef,
        Register,
        Register,
        RegisterSnapshot,
        ValueIsCompressed,
        *mut ZoneLabelRef,
        *mut Register,
        *mut Register,
        *mut RegisterSnapshot,
        *mut ValueIsCompressed,
    > for DeferredCodeInfoImplCheckAndEmitDeferredWriteBarrierClosure_2
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: Register,
        args_7: Register,
        args_8: RegisterSnapshot,
        args_9: ValueIsCompressed,
    ) -> Self {
        DeferredCodeInfoImplCheckAndEmitDeferredWriteBarrierClosure_2::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        )
    }
}

impl
    New_5<
        usize,
        u8,
        i32,
        RegisterSnapshot,
        TrustedPointerTag,
        ZoneLabelRef,
        Register,
        i32,
        RegisterSnapshot,
        TrustedPointerTag,
        *mut ZoneLabelRef,
        *mut Register,
        *mut i32,
        *mut RegisterSnapshot,
        *mut TrustedPointerTag,
    > for DeferredCodeInfoImplCheckAndEmitDeferredTrustedPointerWriteBarrierClosure
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: i32,
        args_7: Register,
        args_8: RegisterSnapshot,
        args_9: TrustedPointerTag,
    ) -> Self {
        DeferredCodeInfoImplCheckAndEmitDeferredTrustedPointerWriteBarrierClosure::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        )
    }
}

impl
    New<
        u8,
        u8,
        usize,
        *mut CheckedObjectToIndex,
        Register,
        Register,
        ZoneLabelRef,
        *mut CheckedObjectToIndex,
        *mut Register,
        *mut Register,
        *mut ZoneLabelRef,
        *mut CheckedObjectToIndex,
    > for DeferredCodeInfoImplGenerateCodeClosure_2
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex)>,
        args: Register,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: *mut CheckedObjectToIndex,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_2::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
        )
    }
}

impl
    New_3<
        RegisterSnapshot,
        usize,
        u8,
        *mut MigrateMapIfNeeded,
        RegisterSnapshot,
        ZoneLabelRef,
        Register,
        *mut MigrateMapIfNeeded,
        *mut RegisterSnapshot,
        *mut ZoneLabelRef,
        *mut Register,
        *mut Register,
        *mut MigrateMapIfNeeded,
    > for DeferredCodeInfoImplGenerateCodeClosure_5
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
        args: RegisterSnapshot,
        args_5: ZoneLabelRef,
        args_6: Register,
        args_7: Register,
        args_8: *mut MigrateMapIfNeeded,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_5::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
            args_8,
        )
    }
}

impl
    New<
        u8,
        u8,
        *mut LoadContextSlot,
        usize,
        Register,
        Register,
        *mut LoadContextSlot,
        ZoneLabelRef,
        *mut Register,
        *mut Register,
        *mut LoadContextSlot,
        *mut ZoneLabelRef,
    > for DeferredCodeInfoImplGenerateCodeClosure_6
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>,
        args: Register,
        args_5: Register,
        args_6: *mut LoadContextSlot,
        args_7: ZoneLabelRef,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_6::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
        )
    }
}

impl
    New_2<
        *mut CheckValueEqualsString,
        usize,
        u8,
        *mut CheckValueEqualsString,
        ZoneLabelRef,
        DeoptimizeReason,
        *mut CheckValueEqualsString,
        *mut ZoneLabelRef,
        DeoptimizeReason,
    > for DeferredCodeInfoImplGenerateCodeClosure_8
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>,
        args: *mut CheckValueEqualsString,
        args_5: ZoneLabelRef,
        args_6: DeoptimizeReason,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_8::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
        )
    }
}

impl New_4<CheckDerivedConstructResult> for DeferredCodeInfoImplGenerateCodeClosure_10 {
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>,
        args: *mut CheckDerivedConstructResult,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_10::new(compilation_info, deferred_scratch, function, args)
    }
}

impl
    New_3<
        usize,
        u8,
        u8,
        *mut MaybeGrowFastElements,
        ZoneLabelRef,
        Register,
        Register,
        *mut MaybeGrowFastElements,
        *mut ZoneLabelRef,
        *mut Register,
        *mut Register,
        *mut Register,
        *mut MaybeGrowFastElements,
    > for DeferredCodeInfoImplGenerateCodeClosure_12
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: Register,
        args_7: Register,
        args_8: *mut MaybeGrowFastElements,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_12::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
            args_8,
        )
    }
}

impl
    New_3<
        u8,
        u8,
        usize,
        *mut Int32ToNumber,
        Register,
        Register,
        ZoneLabelRef,
        *mut Int32ToNumber,
        *mut Register,
        *mut Register,
        Register,
        *mut ZoneLabelRef,
        *mut Int32ToNumber,
    > for DeferredCodeInfoImplGenerateCodeClosure_13
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber)>,
        args: Register,
        args_5: Register,
        args_6: Register,
        args_7: ZoneLabelRef,
        args_8: *mut Int32ToNumber,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_13::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
            args_8,
        )
    }
}

impl
    New<
        u8,
        u8,
        usize,
        *mut Uint32ToNumber,
        Register,
        Register,
        ZoneLabelRef,
        *mut Uint32ToNumber,
        *mut Register,
        *mut Register,
        *mut ZoneLabelRef,
        *mut Uint32ToNumber,
    > for DeferredCodeInfoImplGenerateCodeClosure_14
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber)>,
        args: Register,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: *mut Uint32ToNumber,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_14::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
        )
    }
}

impl
    New<
        u8,
        u8,
        usize,
        *mut IntPtrToNumber,
        Register,
        Register,
        ZoneLabelRef,
        *mut IntPtrToNumber,
        *mut Register,
        *mut Register,
        *mut ZoneLabelRef,
        *mut IntPtrToNumber,
    > for DeferredCodeInfoImplGenerateCodeClosure_15
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber)>,
        args: Register,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: *mut IntPtrToNumber,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_15::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
        )
    }
}

impl New_8<u8, usize, Register, ZoneLabelRef, *mut Register, *mut ZoneLabelRef>
    for DeferredCodeInfoImplGenerateCodeClosure_16
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
        args: Register,
        args_5: ZoneLabelRef,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_16::new(compilation_info, deferred_scratch, function, args, args_5)
    }
}

impl
    New_3<
        i32,
        u8,
        *mut ToNumberOrNumeric,
        usize,
        ObjectConversion,
        Register,
        *mut ToNumberOrNumeric,
        ZoneLabelRef,
        ObjectConversion,
        *mut Register,
        *mut Register,
        *mut ToNumberOrNumeric,
        *mut ZoneLabelRef,
    > for DeferredCodeInfoImplGenerateCodeClosure_17
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>,
        args: ObjectConversion,
        args_5: Register,
        args_6: Register,
        args_7: *mut ToNumberOrNumeric,
        args_8: ZoneLabelRef,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_17::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
            args_8,
        )
    }
}

impl New_4<ThrowReferenceErrorIfTdzHole> for DeferredCodeInfoImplGenerateCodeClosure_18 {
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>,
        args: *mut ThrowReferenceErrorIfTdzHole,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_18::new(compilation_info, deferred_scratch, function, args)
    }
}

impl New_4<ThrowSuperNotCalledIfTdzHole> for DeferredCodeInfoImplGenerateCodeClosure_19 {
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>,
        args: *mut ThrowSuperNotCalledIfTdzHole,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_19::new(compilation_info, deferred_scratch, function, args)
    }
}

impl New_4<ThrowSuperAlreadyCalledIfNotTdzHole> for DeferredCodeInfoImplGenerateCodeClosure_20 {
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>,
        args: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_20::new(compilation_info, deferred_scratch, function, args)
    }
}

impl New_4<ThrowIfNotCallable> for DeferredCodeInfoImplGenerateCodeClosure_21 {
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>,
        args: *mut ThrowIfNotCallable,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_21::new(compilation_info, deferred_scratch, function, args)
    }
}

impl New_4<ThrowIfNotSuperConstructor> for DeferredCodeInfoImplGenerateCodeClosure_22 {
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>,
        args: *mut ThrowIfNotSuperConstructor,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_22::new(compilation_info, deferred_scratch, function, args)
    }
}

impl
    New<
        usize,
        *mut CheckedInternalizedString,
        u8,
        u8,
        ZoneLabelRef,
        *mut CheckedInternalizedString,
        Register,
        Register,
        *mut ZoneLabelRef,
        *mut CheckedInternalizedString,
        *mut Register,
        *mut Register,
    > for DeferredCodeInfoImplGenerateCodeClosure_23
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>,
        args: ZoneLabelRef,
        args_5: *mut CheckedInternalizedString,
        args_6: Register,
        args_7: Register,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_23::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
        )
    }
}

impl New_7 for DeferredCodeInfoImplGenerateTransitionElementsKindClosure {
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
        args: Register,
        args_5: Register,
        args_6: RegisterSnapshot,
        args_7: MapRef,
        args_8: bool,
        args_9: ZoneLabelRef,
        args_10: optional<Register>,
    ) -> Self {
        DeferredCodeInfoImplGenerateTransitionElementsKindClosure::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        )
    }
}

impl New_7 for DeferredCodeInfoImplGenerateTransitionElementsKindClosure_2 {
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
        args: Register,
        args_5: Register,
        args_6: RegisterSnapshot,
        args_7: MapRef,
        args_8: bool,
        args_9: ZoneLabelRef,
        args_10: optional<Register>,
    ) -> Self {
        DeferredCodeInfoImplGenerateTransitionElementsKindClosure_2::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        )
    }
}

impl
    New_8<
        usize,
        *mut Node,
        ZoneLabelRef,
        *mut HandleNoHeapWritesInterrupt,
        *mut ZoneLabelRef,
        *mut HandleNoHeapWritesInterrupt,
    > for DeferredCodeInfoImplGenerateCodeClosure_24
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>,
        args: ZoneLabelRef,
        args_5: *mut HandleNoHeapWritesInterrupt,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_24::new(compilation_info, deferred_scratch, function, args, args_5)
    }
}

impl
    New<
        u8,
        u8,
        usize,
        usize,
        XMMRegister,
        Register,
        ZoneLabelRef,
        ZoneLabelRef,
        *mut XMMRegister,
        *mut Register,
        *mut ZoneLabelRef,
        *mut ZoneLabelRef,
    > for DeferredCodeInfoImplJumpIfUndefinedNanClosure
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
        args: XMMRegister,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: ZoneLabelRef,
    ) -> Self {
        DeferredCodeInfoImplJumpIfUndefinedNanClosure::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
        )
    }
}

impl
    New<
        u8,
        u8,
        usize,
        usize,
        XMMRegister,
        Register,
        ZoneLabelRef,
        ZoneLabelRef,
        *mut XMMRegister,
        *mut Register,
        *mut ZoneLabelRef,
        *mut ZoneLabelRef,
    > for DeferredCodeInfoImplJumpIfHoleNanClosure
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
        args: XMMRegister,
        args_5: Register,
        args_6: ZoneLabelRef,
        args_7: ZoneLabelRef,
    ) -> Self {
        DeferredCodeInfoImplJumpIfHoleNanClosure::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
        )
    }
}

impl
    New_3<
        RegisterSnapshot,
        usize,
        u8,
        u8,
        RegisterSnapshot,
        ZoneLabelRef,
        Register,
        Register,
        *mut RegisterSnapshot,
        *mut ZoneLabelRef,
        *mut Register,
        *mut Register,
        *mut Register,
    > for DeferredCodeInfoImplStringFromCharCodeClosure
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>,
        args: RegisterSnapshot,
        args_5: ZoneLabelRef,
        args_6: Register,
        args_7: Register,
        args_8: Register,
    ) -> Self {
        DeferredCodeInfoImplStringFromCharCodeClosure::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
            args_8,
        )
    }
}

impl
    New_5<
        u32,
        RegisterSnapshot,
        usize,
        u8,
        u8,
        BuiltinStringPrototypeCharCodeOrCodePointAtMode,
        RegisterSnapshot,
        ZoneLabelRef,
        Register,
        Register,
        *mut BuiltinStringPrototypeCharCodeOrCodePointAtMode,
        *mut RegisterSnapshot,
        *mut ZoneLabelRef,
        *mut Register,
        *mut Register,
    > for DeferredCodeInfoImplStringCharCodeOrCodePointAtClosure
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>,
        args: BuiltinStringPrototypeCharCodeOrCodePointAtMode,
        args_5: RegisterSnapshot,
        args_6: ZoneLabelRef,
        args_7: Register,
        args_8: Register,
        args_9: Register,
    ) -> Self {
        DeferredCodeInfoImplStringCharCodeOrCodePointAtClosure::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        )
    }
}

impl New_2<u8, u8, usize, XMMRegister, Register, ZoneLabelRef, *mut XMMRegister, *mut Register, *mut ZoneLabelRef>
    for DeferredCodeInfoImplTruncateDoubleToInt32Closure
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>,
        args: XMMRegister,
        args_5: Register,
        args_6: ZoneLabelRef,
    ) -> Self {
        DeferredCodeInfoImplTruncateDoubleToInt32Closure::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
        )
    }
}

impl
    New_3<
        usize,
        *mut LoadDictionaryField,
        u8,
        u8,
        ZoneLabelRef,
        *mut LoadDictionaryField,
        Register,
        Register,
        *mut ZoneLabelRef,
        *mut LoadDictionaryField,
        *mut Register,
        *mut Register,
        *mut Register,
    > for DeferredCodeInfoImplGenerateCodeClosure_25
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)>,
        args: ZoneLabelRef,
        args_5: *mut LoadDictionaryField,
        args_6: Register,
        args_7: Register,
        args_8: Register,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_25::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
            args_8,
        )
    }
}

impl New_2<usize, usize, u8, ZoneLabelRef, ZoneLabelRef, Register, *mut ZoneLabelRef, *mut ZoneLabelRef, *mut Register>
    for DeferredCodeInfoImplGenerateCodeClosure_26
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>,
        args: ZoneLabelRef,
        args_5: ZoneLabelRef,
        args_6: Register,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_26::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
        )
    }
}

impl
    New_2<
        usize,
        u8,
        *mut Int32ModulusWithOverflow,
        ZoneLabelRef,
        Register,
        *mut Int32ModulusWithOverflow,
        *mut ZoneLabelRef,
        *mut Register,
        *mut Int32ModulusWithOverflow,
    > for DeferredCodeInfoImplGenerateCodeClosure_27
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: *mut Int32ModulusWithOverflow,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_27::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
        )
    }
}

impl
    New<
        usize,
        u8,
        u8,
        *mut Int32ModulusWithOverflow,
        ZoneLabelRef,
        Register,
        Register,
        *mut Int32ModulusWithOverflow,
        *mut ZoneLabelRef,
        *mut Register,
        *mut Register,
        *mut Int32ModulusWithOverflow,
    > for DeferredCodeInfoImplGenerateCodeClosure_28
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: Register,
        args_7: *mut Int32ModulusWithOverflow,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_28::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
        )
    }
}

impl
    New_2<
        usize,
        u8,
        *mut Int32DivideWithOverflow,
        ZoneLabelRef,
        Register,
        *mut Int32DivideWithOverflow,
        *mut ZoneLabelRef,
        *mut Register,
        *mut Int32DivideWithOverflow,
    > for DeferredCodeInfoImplGenerateCodeClosure_29
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>,
        args: ZoneLabelRef,
        args_5: Register,
        args_6: *mut Int32DivideWithOverflow,
    ) -> Self {
        DeferredCodeInfoImplGenerateCodeClosure_29::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
        )
    }
}

impl
    New_6<
        RegisterSnapshot,
        u8,
        Builtin,
        i32,
        usize,
        RegisterSnapshot,
        Register,
        Builtin,
        i32,
        ZoneLabelRef,
        *mut RegisterSnapshot,
        *mut Register,
        Builtin,
        *mut i32,
        *mut ZoneLabelRef,
    > for DeferredCodeInfoImplFn
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
        args: RegisterSnapshot,
        args_5: Register,
        args_6: Builtin,
        args_7: i32,
        args_8: ZoneLabelRef,
    ) -> Self {
        DeferredCodeInfoImplFn::new(compilation_info, deferred_scratch, function, args, args_5, args_6, args_7, args_8)
    }
}

impl
    New_6<
        RegisterSnapshot,
        u8,
        Builtin,
        u8,
        usize,
        RegisterSnapshot,
        Register,
        Builtin,
        Register,
        ZoneLabelRef,
        *mut RegisterSnapshot,
        *mut Register,
        Builtin,
        *mut Register,
        *mut ZoneLabelRef,
    > for DeferredCodeInfoImplFn_2
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
        args: RegisterSnapshot,
        args_5: Register,
        args_6: Builtin,
        args_7: Register,
        args_8: ZoneLabelRef,
    ) -> Self {
        DeferredCodeInfoImplFn_2::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
            args_8,
        )
    }
}

impl
    New_6<
        usize,
        *mut ReduceInterruptBudgetForLoop,
        u8,
        u8,
        u32,
        ZoneLabelRef,
        *mut ReduceInterruptBudgetForLoop,
        Register,
        Register,
        FeedbackSlot,
        *mut ZoneLabelRef,
        *mut *mut ReduceInterruptBudgetForLoop,
        *mut Register,
        *mut Register,
        *mut FeedbackSlot,
    > for DeferredCodeInfoImplFn_4
{
    #[inline(always)]
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
        args: ZoneLabelRef,
        args_5: *mut ReduceInterruptBudgetForLoop,
        args_6: Register,
        args_7: Register,
        args_8: FeedbackSlot,
    ) -> Self {
        DeferredCodeInfoImplFn_4::new(
            compilation_info,
            deferred_scratch,
            function,
            args,
            args_5,
            args_6,
            args_7,
            args_8,
        )
    }
}

pub trait MakeDeferredCode<Function, T, U, V, W, Args0, Args1, Args2, Args3, X, Y, Z, T2>: Sized {
    unsafe fn make_deferred_code(
        this: *mut MaglevAssembler,
        deferred_code_gen: *mut Function,
        args: Args0,
        args_3: *mut U,
        args_4: *mut V,
        args_5: W,
    ) -> *mut Label;
}

pub trait MakeDeferredCode_2<T, U, V, W, Function, Args0, Args1, Args2, X, Y, Z>: Sized {
    unsafe fn make_deferred_code(
        this: *mut MaglevAssembler,
        deferred_code_gen: T,
        args: *mut U,
        args_3: Args1,
        args_4: *mut W,
    ) -> *mut Label;
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn make_deferred_code_i32(
        this: *mut Self,
        deferred_code_gen: *mut FunctionEntryStackCheckGenerateCodeClosure,
        args: *mut ZoneLabelRef,
        args_3: *mut *mut FunctionEntryStackCheck,
        args_4: *mut Builtin,
        args_5: *const i32,
    ) -> *mut Label {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImplGenerateCodeClosure>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            DeferredCodeInfoImplGenerateCodeClosure::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                FunctionEntryStackCheckGenerateCodeClosure::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_generate_code_closure(
        this: *mut Self,
        deferred_code_gen: *mut CheckMapsWithMigrationAndDeoptGenerateCodeClosure,
        args: *const RegisterSnapshot,
        args_3: *mut MapCompare,
        args_4: *mut *mut CheckMapsWithMigrationAndDeopt,
    ) -> *mut Label {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImplGenerateCodeClosure_3>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            DeferredCodeInfoImplGenerateCodeClosure_3::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                CheckMapsWithMigrationAndDeoptGenerateCodeClosure::to_fn(deferred_code_gen),
                *args,
                args_3,
                *args_4,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_check_maps_with_migration(
        this: *mut Self,
        deferred_code_gen: *mut CheckMapsWithMigrationGenerateCodeClosure,
        args: *mut RegisterSnapshot,
        args_3: *mut ZoneLabelRef,
        args_4: *mut MapCompare,
        args_5: *mut *mut CheckMapsWithMigration,
    ) -> *mut Label {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImplGenerateCodeClosure_4>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            DeferredCodeInfoImplGenerateCodeClosure_4::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                CheckMapsWithMigrationGenerateCodeClosure::to_fn(deferred_code_gen),
                *args,
                *args_3,
                args_4,
                *args_5,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }
}

pub trait MakeDeferredCode_3<T, U, V, W, X, Y, Function, Args0, Args1, Args2, Args3, Args4, Z, T2, T2_2, T2_3>:
    Sized
{
    unsafe fn make_deferred_code(
        this: *mut MaglevAssembler,
        deferred_code_gen: T,
        args: *mut U,
        args_3: *mut V,
        args_4: *mut W,
        args_5: *mut X,
        args_6: *mut Y,
    ) -> *mut Label;
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn make_deferred_code_register_snapshot(
        this: *mut Self,
        deferred_code_gen: *mut LoadTaggedFieldByFieldIndexGenerateCodeClosure,
        args: *mut Register,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *const RegisterSnapshot,
        args_6: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImplGenerateCodeClosure_7>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            DeferredCodeInfoImplGenerateCodeClosure_7::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                LoadTaggedFieldByFieldIndexGenerateCodeClosure::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_register_register(
        this: *mut Self,
        deferred_code_gen: *mut StoreContextSlotWithWriteBarrierGenerateCodeClosure,
        args: *mut Register,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut *mut StoreContextSlotWithWriteBarrier,
        args_7: *mut ZoneLabelRef,
        args_8: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImplGenerateCodeClosure_9>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            DeferredCodeInfoImplGenerateCodeClosure_9::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                StoreContextSlotWithWriteBarrierGenerateCodeClosure::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
                *args_7,
                *args_8,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_register_register_snapshot(
        this: *mut Self,
        deferred_code_gen: *mut HasInPrototypeChainGenerateCodeClosure,
        args: *const RegisterSnapshot,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut Register,
        args_7: *mut Register,
        args_8: *mut *mut HasInPrototypeChain,
        args_9: *mut ZoneLabelRef,
        args_10: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImplGenerateCodeClosure_11>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            DeferredCodeInfoImplGenerateCodeClosure_11::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                HasInPrototypeChainGenerateCodeClosure::to_fn(deferred_code_gen),
                *args,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
                *args_7,
                *args_8,
                *args_9,
                *args_10,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_fn(
        this: *mut Self,
        deferred_code_gen: Option<unsafe fn(*mut Self, usize, *mut Node, i32)>,
        args: *mut ZoneLabelRef,
        args_3: *mut *mut Node,
        args_4: *mut ReduceInterruptBudgetType,
    ) -> *mut Label {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImplFn_3>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            DeferredCodeInfoImplFn_3::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                deferred_code_gen,
                *args,
                *args_3,
                *args_4,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }
}

impl<
    Function: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
> MakeDeferredCode<Function, T, U, V, *mut W, *mut T, *mut T2_2, *mut T2_3, *mut T2_4, X, Y, Z, T2> for MaglevAssembler
where
    DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, X, Y, Z, T2), tuple_4<T, U, V, W>>:
        New<X, Y, Z, T2, T, U, V, W, *mut T, *mut T2_2, *mut T2_3, *mut T2_4>,
    Function: ToFn<X, Y, Z, T2>,
{
    #[inline(always)]
    unsafe fn make_deferred_code(
        this: *mut Self,
        deferred_code_gen: *mut Function,
        args: *mut T,
        args_3: *mut U,
        args_4: *mut V,
        args_5: *mut W,
    ) -> *mut Label {
        MaglevAssembler::make_deferred_code_ref::<Function, T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            this,
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
        )
    }
}

impl<Function: Copy, T: Copy, U: Copy, V: Copy, Z: Copy, Args2: Copy, W: Copy, X: Copy, Y: Copy>
    MakeDeferredCode_2<*mut Function, T, U, V, Function, *mut Z, *mut U, Args2, W, X, Y> for MaglevAssembler
where
    DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, W, X, Y), tuple_3<T, U, V>>:
        New_2<W, X, Y, T, U, V, *mut Z, *mut U, Args2>,
    Function: ToFn_2<W, X, Y>,
{
    #[inline(always)]
    unsafe fn make_deferred_code(
        this: *mut Self,
        deferred_code_gen: *mut Function,
        args: *mut T,
        args_3: *mut U,
        args_4: *mut V,
    ) -> *mut Label {
        MaglevAssembler::make_deferred_code_move::<Function, T, U, V, W, X, Y, Z, Args2>(
            this,
            deferred_code_gen,
            args,
            args_3,
            args_4,
        )
    }
}

impl
    MakeDeferredCode<
        FunctionEntryStackCheckGenerateCodeClosure,
        ZoneLabelRef,
        *mut FunctionEntryStackCheck,
        Builtin,
        *const i32,
        *mut ZoneLabelRef,
        *mut FunctionEntryStackCheck,
        *mut Builtin,
        *const i32,
        (),
        (),
        (),
        (),
    > for MaglevAssembler
{
    #[inline(always)]
    unsafe fn make_deferred_code(
        this: *mut Self,
        deferred_code_gen: *mut FunctionEntryStackCheckGenerateCodeClosure,
        args: *mut ZoneLabelRef,
        args_3: *mut *mut FunctionEntryStackCheck,
        args_4: *mut Builtin,
        args_5: *const i32,
    ) -> *mut Label {
        MaglevAssembler::make_deferred_code_i32(this, deferred_code_gen, args, args_3, args_4, args_5)
    }
}

impl<
    Function: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    Args0: Copy,
    T2_2: Copy,
    Args2: Copy,
    T2_3: Copy,
    T2_4: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
>
    MakeDeferredCode_3<
        *mut Function,
        T,
        U,
        Register,
        V,
        W,
        Function,
        Args0,
        *mut T2_2,
        Args2,
        *mut T2_3,
        *mut T2_4,
        X,
        Y,
        Z,
        T2,
    > for MaglevAssembler
where
    DeferredCodeInfoImpl_2<Function, unsafe fn(*mut Self, X, Y, u8, Z, T2), tuple_6<T, U, Register, V, W>>:
        New_3<X, Y, Z, T2, T, U, V, W, Args0, *mut T2_2, Args2, *mut T2_3, *mut T2_4>,
    Function: maglev_ir::ToFn<X, Y, Z, T2>,
{
    #[inline(always)]
    unsafe fn make_deferred_code(
        this: *mut Self,
        deferred_code_gen: *mut Function,
        args: *mut T,
        args_3: *mut U,
        args_4: *mut Register,
        args_5: *mut V,
        args_6: *mut W,
    ) -> *mut Label {
        MaglevAssembler::make_deferred_code::<Function, T, U, V, W, X, Y, Z, T2, Args0, T2_2, Args2, T2_3, T2_4>(
            this,
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy, Args2: Copy>
    MakeDeferredCode_3<
        Option<unsafe fn(*mut MaglevAssembler, T, U, V, W, X)>,
        Y,
        Z,
        T2,
        T2_2,
        T2_3,
        Option<unsafe fn(*mut MaglevAssembler, T, U, V, W, X)>,
        *mut Y,
        *mut Z,
        Args2,
        *mut T2_2,
        *mut T2_3,
        (),
        (),
        (),
        (),
    > for MaglevAssembler
where
    DeferredCodeInfoImpl_2<
        Option<unsafe fn(*mut Self, T, U, V, W, X)>,
        unsafe fn(*mut Self, T, U, V, W, X),
        tuple_6<Y, Z, T2, T2_2, T2_3>,
    >: New_6<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, *mut Y, *mut Z, Args2, *mut T2_2, *mut T2_3>,
{
    #[inline(always)]
    unsafe fn make_deferred_code(
        this: *mut Self,
        deferred_code_gen: Option<unsafe fn(*mut MaglevAssembler, T, U, V, W, X)>,
        args: *mut Y,
        args_3: *mut Z,
        args_4: *mut T2,
        args_5: *mut T2_2,
        args_6: *mut T2_3,
    ) -> *mut Label {
        MaglevAssembler::make_deferred_code_ref_fn::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, Args2>(
            this,
            deferred_code_gen,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
        )
    }
}

impl
    MakeDeferredCode_2<
        Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
        ZoneLabelRef,
        *mut Node,
        ReduceInterruptBudgetType,
        Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
        *mut ZoneLabelRef,
        *mut *mut Node,
        *mut ReduceInterruptBudgetType,
        (),
        (),
        (),
    > for MaglevAssembler
{
    #[inline(always)]
    unsafe fn make_deferred_code(
        this: *mut Self,
        deferred_code_gen: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
        args: *mut ZoneLabelRef,
        args_3: *mut *mut Node,
        args_4: *mut ReduceInterruptBudgetType,
    ) -> *mut Label {
        MaglevAssembler::make_deferred_code_fn(this, deferred_code_gen, args, args_3, args_4)
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn jump_to_deferred_if_store_context_slot_with_write_barrier(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut StoreContextSlotWithWriteBarrierGenerateCodeClosure,
        args: *mut Register,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut Register,
        args_7: *mut *mut StoreContextSlotWithWriteBarrier,
        args_8: *mut ZoneLabelRef,
        args_9: *mut ZoneLabelRef,
    ) {
        if FlagValues::CODE_COMMENTS.to_bool() {
            AssemblerBase::record_comment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"-- Jump to deferred code".as_ptr(),
                    __size: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_29_VALUE.p() }),
            );
        }
        Self::jump_if(
            this,
            cond,
            Self::make_deferred_code_register_register(
                this,
                deferred_code_gen,
                args,
                args_4,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
            ),
            LabelDistance::Far,
        );
    }

    #[inline]
    pub unsafe fn jump_to_deferred_if_register(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: *mut HasInPrototypeChainGenerateCodeClosure,
        args: *const RegisterSnapshot,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut Register,
        args_7: *mut Register,
        args_8: *mut Register,
        args_9: *mut *mut HasInPrototypeChain,
        args_10: *mut ZoneLabelRef,
        args_11: *mut ZoneLabelRef,
    ) {
        if FlagValues::CODE_COMMENTS.to_bool() {
            AssemblerBase::record_comment(
                this as *mut AssemblerBase,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"-- Jump to deferred code".as_ptr(),
                    __size: 24,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_649_VALUE.p() }),
            );
        }
        Self::jump_if(
            this,
            cond,
            Self::make_deferred_code_register_register_snapshot(
                this,
                deferred_code_gen,
                args,
                args_4,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
                args_10,
                args_11,
            ),
            LabelDistance::Far,
        );
    }
}

#[inline]
pub unsafe fn allocate_slow<T: Copy>(
    masm: *mut MaglevAssembler,
    mut register_snapshot: RegisterSnapshot,
    object: Register,
    builtin: Builtin,
    size_in_bytes: T,
    mut done: ZoneLabelRef,
) where
    MaglevAssembler: Move<Register, T>,
{
    // Remove {object} from snapshot, since it is the returned allocated
    // HeapObject.
    RegListBase::<Register>::clear(&raw mut register_snapshot.live_registers, object);
    RegListBase::<Register>::clear(&raw mut register_snapshot.live_tagged_registers, object);
    {
        rt::scoped!(
            SaveRegisterStateForCall,
            save_register_state = SaveRegisterStateForCall::new(masm, register_snapshot)
        );
        <MaglevAssembler as Move<Register, T>>::move_(
            masm,
            StaticCallInterfaceDescriptor::<AllocateDescriptor>::get_register_parameter_i32(
                AllocateDescriptorParameterIndices::RequestedSize as i32,
            ),
            size_in_bytes,
        );
        MaglevAssembler::call_builtin(masm, builtin);
        SaveRegisterStateForCall::define_safepoint(&raw mut save_register_state);
        MaglevAssembler::move_register_register(masm, object, RETURN_REGISTER0);
    }
    MaglevAssembler::jump(masm, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
}

pub unsafe fn allocate_slow_plain_i32(
    p0: *mut MaglevAssembler,
    p1: RegisterSnapshot,
    p2: u8,
    p3: Builtin,
    p4: i32,
    p5: usize,
) {
    allocate_slow::<i32>(p0, p1, rt::same_bytes(p2), p3, p4, rt::same_bytes(p5))
}

pub unsafe fn allocate_slow_plain_register(
    p0: *mut MaglevAssembler,
    p1: RegisterSnapshot,
    p2: u8,
    p3: Builtin,
    p4: u8,
    p5: usize,
) {
    allocate_slow::<Register>(p0, p1, rt::same_bytes(p2), p3, rt::same_bytes(p4), rt::same_bytes(p5))
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn assert_context_cell_state(
        this: *mut Self,
        cell: Register,
        state: ContextCellState,
        condition: Condition,
    ) {
        if !FlagValues::SLOW_DEBUG_CODE.to_bool() {
            return;
        }
        rt::object!(temps = TemporaryRegisterScope::construct(this));
        let scratch = TemporaryRegisterScope::acquire_scratch(temps);
        Self::load_context_cell_state(this, scratch, cell);
        Self::compare_int32_and_assert_i32(this, scratch, state as i32, condition, AbortReason::UnexpectedValue);
    }

    #[inline]
    pub unsafe fn load_context_cell_tagged_value(this: *mut Self, value: Register, cell: Register) {
        const { assert!(ContextCellState::Const as i32 == 0) };
        const { assert!(ContextCellState::Smi as i32 == 1) };
        Self::assert_context_cell_state(this, cell, ContextCellState::Smi, Condition::LessThanEqual);
        Self::load_tagged_field_register(this, value, cell, offset_of!(ContextCell, tagged_value) as i32);
    }

    /// Whether {value} is a constant that {StoreTaggedFieldNoWriteBarrier} can
    /// store as an immediate, without materializing it in a register.
    #[inline]
    pub unsafe fn can_store_tagged_constant(value: *mut ValueNode) -> bool {
        if !Self::SUPPORTS_STORE_TAGGED_CONSTANT {
            return false;
        }
        match NodeBase::opcode(&raw const (*value).base.base) {
            Opcode::SmiConstant | Opcode::HeapConstant => true,
            Opcode::RootConstant => {
                MacroAssemblerBase::can_be_immediate(RootConstant::index(NodeBase::cast::<RootConstant>(
                    &raw mut (*value).base.base,
                )))
            }
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn compare_instance_type_and_jump_if(
        this: *mut Self,
        map: Register,
        type_: InstanceType,
        cond: Condition,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Self::compare_instance_type(this, map, type_);
        Self::jump_if(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_map_with_root_and_emit_eager_deopt_if(
        this: *mut Self,
        reg: Register,
        index: RootIndex,
        scratch: Register,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut CheckNumber,
    ) {
        Self::compare_map_with_root(this, reg, index, scratch);
        Self::emit_eager_deopt_if::<CheckNumber>(this, cond, reason, node);
    }

    #[inline]
    pub unsafe fn compare_tagged_root_and_emit_eager_deopt_if(
        this: *mut Self,
        reg: Register,
        index: RootIndex,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut CheckNumber,
    ) {
        MacroAssembler::compare_tagged_root(this as *mut MacroAssembler, reg, index);
        Self::emit_eager_deopt_if::<CheckNumber>(this, cond, reason, node);
    }

    #[inline]
    pub unsafe fn compare_uint32_and_emit_eager_deopt_if(
        this: *mut Self,
        reg: Register,
        imm: i32,
        cond: Condition,
        reason: DeoptimizeReason,
        node: *mut CheckUint32IsSmi,
    ) {
        MacroAssembler::cmp(this as *mut MacroAssembler, reg, imm);
        Self::emit_eager_deopt_if::<CheckUint32IsSmi>(this, cond, reason, node);
    }

    #[inline]
    pub unsafe fn compare_int32_and_branch(
        this: *mut Self,
        r1: Register,
        value: i32,
        cond: Condition,
        if_true: *mut BasicBlock,
        if_false: *mut BasicBlock,
        next_block: *mut BasicBlock,
    ) {
        Self::compare_int32_and_branch_label(
            this,
            r1,
            value,
            cond,
            BasicBlock::label(if_true),
            LabelDistance::Far,
            if_true == next_block,
            BasicBlock::label(if_false),
            LabelDistance::Far,
            if_false == next_block,
        );
    }

    #[inline]
    pub unsafe fn compare_int32_and_branch_register(
        this: *mut Self,
        r1: Register,
        r2: Register,
        cond: Condition,
        if_true: *mut BasicBlock,
        if_false: *mut BasicBlock,
        next_block: *mut BasicBlock,
    ) {
        Self::compare_int32_and_branch_register_label(
            this,
            r1,
            r2,
            cond,
            BasicBlock::label(if_true),
            LabelDistance::Far,
            if_true == next_block,
            BasicBlock::label(if_false),
            LabelDistance::Far,
            if_false == next_block,
        );
    }

    #[inline]
    pub unsafe fn compare_int_ptr_and_branch(
        this: *mut Self,
        r1: Register,
        value: i32,
        cond: Condition,
        if_true: *mut BasicBlock,
        if_false: *mut BasicBlock,
        next_block: *mut BasicBlock,
    ) {
        Self::compare_int_ptr_and_branch_label(
            this,
            r1,
            value,
            cond,
            BasicBlock::label(if_true),
            LabelDistance::Far,
            if_true == next_block,
            BasicBlock::label(if_false),
            LabelDistance::Far,
            if_false == next_block,
        );
    }

    #[inline]
    pub unsafe fn branch(
        this: *mut Self,
        condition: Condition,
        if_true: *mut BasicBlock,
        if_false: *mut BasicBlock,
        next_block: *mut BasicBlock,
    ) {
        Self::branch_label(
            this,
            condition,
            BasicBlock::label(if_true),
            LabelDistance::Far,
            if_true == next_block,
            BasicBlock::label(if_false),
            LabelDistance::Far,
            if_false == next_block,
        );
    }

    #[inline]
    pub unsafe fn branch_label(
        this: *mut Self,
        condition: Condition,
        if_true: *mut Label,
        true_distance: LabelDistance,
        fallthrough_when_true: bool,
        if_false: *mut Label,
        false_distance: LabelDistance,
        fallthrough_when_false: bool,
    ) {
        if fallthrough_when_false {
            if fallthrough_when_true {
                // If both paths are a fallthrough, do nothing.
                return;
            }
            // Jump over the false block if true, otherwise fall through into it.
            Self::jump_if(this, condition, if_true, true_distance);
        } else {
            // Jump to the false block if true.
            Self::jump_if(this, negate_condition(condition), if_false, false_distance);
            // Jump to the true block if it's not the next block.
            if !fallthrough_when_true {
                Self::jump(this, if_true, true_distance);
            }
        }
    }

    #[inline]
    pub unsafe fn load_tagged_field(this: *mut Self, result: Register, operand: Operand) {
        MacroAssembler::load_tagged_field(this as *mut MacroAssembler, result, operand);
    }

    #[inline]
    pub unsafe fn load_tagged_field_register(this: *mut Self, result: Register, object: Register, offset: i32) {
        MacroAssembler::load_tagged_field(this as *mut MacroAssembler, result, field_mem_operand(object, offset));
    }

    #[inline]
    pub unsafe fn load_and_untag_tagged_signed_field(this: *mut Self, result: Register, object: Register, offset: i32) {
        MacroAssembler::smi_untag_field(this as *mut MacroAssembler, result, field_mem_operand(object, offset));
    }

    #[inline]
    pub unsafe fn load_heap_number_or_oddball_value(this: *mut Self, result: XMMRegister, object: Register) {
        const { assert!(offset_of!(HeapNumber, value) == offset_of!(Oddball, to_number_raw)) };
        Self::load_heap_number_value(this, result, object);
    }
}

pub unsafe fn push_arguments_for_builtin<Args0: Copy, Descriptor: Copy, const N: i32, const M: usize>(
    mut masm: *mut MaglevAssembler,
    mut args: tuple<Args0>,
) where
    PushAllHelper<Args0>: Push<Args0, M> + PushReverse<Args0, M>,
{
    apply_move_3::<PushArgumentsForBuiltinClosure<Descriptor, Args0>, *mut tuple<Args0>, N, M>(
        &mut PushArgumentsForBuiltinClosure::<Descriptor, Args0> { masm: &raw mut masm, _of: std::marker::PhantomData },
        &raw mut args,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushArgumentsForBuiltinClosure<Descriptor, Args0> {
    pub masm: *mut *mut MaglevAssembler,
    pub _of: std::marker::PhantomData<(Descriptor, Args0)>,
}

impl<Descriptor: Copy, Args0: Copy> PushArgumentsForBuiltinClosure<Descriptor, Args0> {
    #[inline]
    pub unsafe fn call<const N: i32, const M: usize>(this: *const Self, stack_args: Args0)
    where
        PushAllHelper<Args0>: Push<Args0, M> + PushReverse<Args0, M>,
    {
        if matches!(StackArgumentOrder::stack_argument_order(N), StackArgumentOrder::Default) {
            MaglevAssembler::push_3::<Args0, PushAllHelper<Args0>, M>(*(*this).masm, stack_args);
        } else {
            MaglevAssembler::push_reverse::<Args0, M>(*(*this).masm, stack_args);
        }
    }
}

pub type PushArgumentsForBuiltinClosureConstructWithFeedbackDescriptor =
    PushArgumentsForBuiltinClosure<ConstructWithFeedbackDescriptor, Handle<FeedbackVector>>;

pub type PushArgumentsForBuiltinClosureForInNextDescriptor =
    PushArgumentsForBuiltinClosure<ForInNextDescriptor, Handle<FeedbackVector>>;

pub type PushArgumentsForBuiltinClosureDefineKeyedOwnWithVectorDescriptor =
    PushArgumentsForBuiltinClosure<DefineKeyedOwnWithVectorDescriptor, Handle<FeedbackVector>>;

pub type PushArgumentsForBuiltinClosureConstructWithSpreadWithFeedbackDescriptorFeedbackVector =
    PushArgumentsForBuiltinClosure<ConstructWithSpreadWithFeedbackDescriptor, Handle<FeedbackVector>>;

pub type PushArgumentsForBuiltinClosureCallWithSpreadDescriptor =
    PushArgumentsForBuiltinClosure<CallWithSpreadDescriptor, transform_view<CallWithSpreadArgsNoSpreadClosure>>;

pub type PushArgumentsForBuiltinClosureConstructWithSpreadWithFeedbackDescriptorI32 = PushArgumentsForBuiltinClosure<
    ConstructWithSpreadWithFeedbackDescriptor,
    transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
>;

impl<Args0: Copy, Descriptor: Copy, const N: i32, const M: usize> js_operator::Call<Args0, *mut Args0, N, M, ()>
    for PushArgumentsForBuiltinClosure<Descriptor, Args0>
where
    PushAllHelper<Args0>: Push<Args0, M> + PushReverse<Args0, M>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, stack_args: Args0) {
        PushArgumentsForBuiltinClosure::<Descriptor, Args0>::call::<N, M>(this, stack_args)
    }
}

pub unsafe fn move_arguments_for_builtin_native_context<
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    Args4: Copy,
    const BUILTIN: i32,
    T: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_3: *mut Args1,
    args_4: *mut Args2,
    args_5: *mut Args3,
    args_6: *mut Args4,
) where
    *mut tuple_4<Args1, Args2, Args3, Args4>: TupleForEachWithIndex_2<
            MoveArgumentsForBuiltinClosure<BUILTIN, Handle<NativeContext>, Args1, Args2, Args3, Args4>,
            T,
        >,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_6::<*mut Handle<NativeContext>, *mut Args1, *mut Args2, *mut Args3, *mut Args4>::with_u(
        args, args_3, args_4, args_5, args_6,
    );
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        tuple_drop_move_tuple_ref_2::<Handle<NativeContext>, Args1, Args2, Args3, *mut Args4, Args4>(
            &raw mut args_tuple,
        );
    // Split args into register and stack args.
    let mut register_args = tuple_head_4::<tuple_4<Args1, Args2, Args3, Args4>, Args1, Args2, Args3, Args4>(
        &raw mut args_tuple_without_context,
    );
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    <*mut tuple_4<Args1, Args2, Args3, Args4> as TupleForEachWithIndex_2<
        MoveArgumentsForBuiltinClosure<BUILTIN, Handle<NativeContext>, Args1, Args2, Args3, Args4>,
        T,
    >>::tuple_for_each_with_index(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosure::<BUILTIN, Handle<NativeContext>, Args1, Args2, Args3, Args4> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
    let context =
        get_0_5::<*mut Handle<NativeContext>, *mut Args1, *mut Args2, *mut Args3, *mut Args4>(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::move_register_heap_object(
        masm,
        CallInterfaceDescriptor::context_register(),
        Handle::<HeapObject>::from_handle::<NativeContext>(*context),
    );
}

pub trait MoveArgumentsForBuiltin_2<Args0, T, Args2, Args3, U, const BUILTIN: i32, Args1, Args4, V, W>: Sized {
    unsafe fn move_arguments_for_builtin(
        masm: *mut MaglevAssembler,
        args: *mut Args0,
        args_3: *mut T,
        args_4: *mut Args2,
        args_5: *mut Args3,
        args_6: U,
    );
}

pub unsafe fn move_arguments_for_builtin_native_context_2<const BUILTIN: i32, T: Copy>(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_3: *mut Input,
    args_4: *mut Input,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = TupleInputMoveInput::with_u(args, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        tuple_drop_tuple_ref::<TupleInputMoveInput, Input, Input, 1>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_2::<Input, Input>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_input_11::<BUILTIN, Handle<NativeContext>, T>(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosure_2::<BUILTIN, Handle<NativeContext>, Input, Input> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
    let context = get_0_4::<*mut Handle<NativeContext>, *mut Input, *mut Input>(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::move_register_heap_object(
        masm,
        CallInterfaceDescriptor::context_register(),
        Handle::<HeapObject>::from_handle::<NativeContext>(*context),
    );
}

pub trait MoveArgumentsForBuiltin<
    T,
    U,
    V,
    const BUILTIN: i32,
    Args0,
    Args1,
    Args2,
    W,
    const N: usize,
    const M: usize,
    X,
>: Sized
{
    unsafe fn move_arguments_for_builtin(masm: *mut MaglevAssembler, args: *mut T, args_3: *mut U, args_4: *mut V);
}

pub unsafe fn move_arguments_for_builtin_native_context_3<T: Copy, const BUILTIN: i32, Args1: Copy, U: Copy>(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_3: *mut T,
) where
    *mut tuple<T>: TupleForEachWithIndex_3<MoveArgumentsForBuiltinClosure_4<BUILTIN, Handle<NativeContext>, Args1>, U>,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_2::<*mut Handle<NativeContext>, *mut T>::with_u(args, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_move_tuple_ref_3::<Handle<NativeContext>, T>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head::<tuple<T>, T>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    <*mut tuple<T> as TupleForEachWithIndex_3<
        MoveArgumentsForBuiltinClosure_4<BUILTIN, Handle<NativeContext>, Args1>,
        U,
    >>::tuple_for_each_with_index(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosure_4::<BUILTIN, Handle<NativeContext>, Args1> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
    let context = get_0_tuple_ref_2::<*mut Handle<NativeContext>, *mut T>(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::move_register_heap_object(
        masm,
        CallInterfaceDescriptor::context_register(),
        Handle::<HeapObject>::from_handle::<NativeContext>(*context),
    );
}

pub trait MoveArgumentsForBuiltin_3<T, U, const BUILTIN: i32, Args0, Args1, V, const N: usize, const M: usize, W>:
    Sized
{
    unsafe fn move_arguments_for_builtin(masm: *mut MaglevAssembler, args: *mut T, args_3: *mut U);
}

pub unsafe fn move_arguments_for_builtin_maglev_assembler_native_context<
    T: Copy,
    U: Copy,
    const BUILTIN: i32,
    Args1: Copy,
    V: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_3: *mut T,
    args_4: *mut i32,
    args_5: *mut Handle<U>,
) where
    *mut tuple_3<T, i32, Handle<U>>: TupleForEachWithIndex<
            MoveArgumentsForBuiltinClosure_3<BUILTIN, Handle<NativeContext>, Args1, i32, Handle<U>>,
            V,
        >,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple =
        tuple_4::<*mut Handle<NativeContext>, *mut T, *mut i32, *mut Handle<U>>::with_u(args, args_3, args_4, args_5);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        tuple_drop_move_tuple_ref::<Handle<NativeContext>, T, i32, Handle<U>>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_tuple_ref::<T, i32, Handle<U>>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    <*mut tuple_3<T, i32, Handle<U>> as TupleForEachWithIndex<
        MoveArgumentsForBuiltinClosure_3<BUILTIN, Handle<NativeContext>, Args1, i32, Handle<U>>,
        V,
    >>::tuple_for_each_with_index(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosure_3::<BUILTIN, Handle<NativeContext>, Args1, i32, Handle<U>> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
    let context =
        get_0_tuple_ref_6::<*mut Handle<NativeContext>, *mut T, *mut i32, *mut Handle<U>>(&raw mut args_tuple);
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    MaglevAssembler::move_register_heap_object(
        masm,
        CallInterfaceDescriptor::context_register(),
        Handle::<HeapObject>::from_handle::<NativeContext>(*context),
    );
}

pub trait MoveArgumentsForBuiltin_4<Args0, T, Args2, Args3, const BUILTIN: i32, Args1, U>: Sized {
    unsafe fn move_arguments_for_builtin(
        masm: *mut MaglevAssembler,
        args: *mut Args0,
        args_3: *mut T,
        args_4: *mut Args2,
        args_5: *mut Args3,
    );
}

pub unsafe fn move_arguments_for_builtin_maglev_assembler_input<
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    const BUILTIN: i32,
    T: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Args1,
    args_4: *mut Args2,
    args_5: *mut Args3,
) where
    *mut tuple_3<Args1, Args2, Args3>:
        TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_3<BUILTIN, Input, Args1, Args2, Args3>, T>,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple =
        tuple_4::<*mut Input, *mut Args1, *mut Args2, *mut Args3>::with_u(args, args_3, args_4, args_5);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_move_tuple_ref::<Input, Args1, Args2, Args3>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_tuple_ref::<Args1, Args2, Args3>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    <*mut tuple_3<Args1, Args2, Args3> as TupleForEachWithIndex<
        MoveArgumentsForBuiltinClosure_3<BUILTIN, Input, Args1, Args2, Args3>,
        T,
    >>::tuple_for_each_with_index(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosure_3::<BUILTIN, Input, Args1, Args2, Args3> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    const N: usize,
    const M: usize,
    const BUILTIN: i32,
    Args0: Copy,
    Args1: Copy,
    Args2: Copy,
    X: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut T,
    args_3: *mut U,
    args_4: *mut V,
) where
    *mut tuple_3<*mut T, *mut U, *mut V>: TupleDrop<W, N>,
    *mut W: TupleHead<W, M> + TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<BUILTIN, Args0, Args1, Args2>, X>,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_3::<*mut T, *mut U, *mut V>::with_u(args, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        <*mut tuple_3<*mut T, *mut U, *mut V> as TupleDrop<W, N>>::tuple_drop(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = <*mut W as TupleHead<W, M>>::tuple_head(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    <*mut W as TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<BUILTIN, Args0, Args1, Args2>, X>>::tuple_for_each_with_index(&raw mut register_args, &mut MoveArgumentsForBuiltinClosure_2::<BUILTIN, Args0, Args1, Args2> { masm: &raw mut masm, _of: std::marker::PhantomData });
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_i32_iota_view_transform_view(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut i32,
    args_5: *mut Input,
    args_6: *mut transform_view<CallWithSpreadArgsNoSpreadClosure>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = TupleInputMoveInputI32::with_u(args, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_move_tuple_ref_2::<
        Input,
        Input,
        i32,
        Input,
        *mut transform_view<CallWithSpreadArgsNoSpreadClosure>,
        transform_view<CallWithSpreadArgsNoSpreadClosure>,
    >(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_input(&raw mut args_tuple_without_context);
    let mut stack_args = tuple_drop::<TupleI32InputI32, transform_view<CallWithSpreadArgsNoSpreadClosure>, 3>(
        &raw mut args_tuple_without_context,
    );
    // Split stack args into fixed and variable.
    let vararg_stack_args = tuple_drop::<
        tuple<transform_view<CallWithSpreadArgsNoSpreadClosure>>,
        transform_view<CallWithSpreadArgsNoSpreadClosure>,
        0,
    >(&raw mut stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if matches!(CallWithSpreadDescriptor::STACK_ARGUMENT_ORDER, StackArgumentOrder::Default) {
        push_arguments_for_builtin::<
            transform_view<CallWithSpreadArgsNoSpreadClosure>,
            CallWithSpreadDescriptor,
            { CallWithSpreadDescriptor::STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, vararg_stack_args);
    } else {
        push_arguments_for_builtin::<
            transform_view<CallWithSpreadArgsNoSpreadClosure>,
            CallWithSpreadDescriptor,
            { CallWithSpreadDescriptor::STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, vararg_stack_args);
    }
    tuple_for_each_with_index_input_3(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosureCallWithSpread { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_move<
    Args1: Copy,
    T: Copy,
    const N: usize,
    const M: usize,
    const BUILTIN: i32,
    U: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Args1,
) where
    *mut tuple_2<*mut Input, *mut Args1>: TupleDrop<T, N>,
    *mut T: TupleHead<T, M> + TupleForEachWithIndex_3<MoveArgumentsForBuiltinClosure_4<BUILTIN, Input, Args1>, U>,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_2::<*mut Input, *mut Args1>::with_u(args, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        <*mut tuple_2<*mut Input, *mut Args1> as TupleDrop<T, N>>::tuple_drop(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = <*mut T as TupleHead<T, M>>::tuple_head(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    <*mut T as TupleForEachWithIndex_3<MoveArgumentsForBuiltinClosure_4<BUILTIN, Input, Args1>, U>>::tuple_for_each_with_index(&raw mut register_args, &mut MoveArgumentsForBuiltinClosure_4::<BUILTIN, Input, Args1> { masm: &raw mut masm, _of: std::marker::PhantomData });
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_input_2<
    T: Copy,
    Args2: Copy,
    Args3: Copy,
    U: Copy,
    V: Copy,
    const BUILTIN: i32,
    Args1: Copy,
    Args4: Copy,
    W: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut T,
    args_4: *mut Args2,
    args_5: *mut Args3,
    args_6: U,
) where
    *const tuple_6<*mut Input, *mut T, *mut Args2, *mut Args3, U>: TupleSliceImpl_3<T, Args2, Args3, V>,
    *mut tuple_4<T, Args2, Args3, V>:
        TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosure<BUILTIN, Input, Args1, Args2, Args3, Args4>, W>,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple =
        tuple_6::<*mut Input, *mut T, *mut Args2, *mut Args3, U>::with_u(args, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        tuple_drop_move_tuple_ref_2::<Input, T, Args2, Args3, U, V>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args =
        tuple_head_4::<tuple_4<T, Args2, Args3, V>, T, Args2, Args3, V>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    <*mut tuple_4<T, Args2, Args3, V> as TupleForEachWithIndex_2<
        MoveArgumentsForBuiltinClosure<BUILTIN, Input, Args1, Args2, Args3, Args4>,
        W,
    >>::tuple_for_each_with_index(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosure::<BUILTIN, Input, Args1, Args2, Args3, Args4> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_input_construct_with_spread_with_feedback(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut Input,
    args_7: *mut TaggedTaggedIndex,
    args_8: *mut Handle<FeedbackVector>,
    args_9: *mut transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = TupleInputMoveI32Input::new(args, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_input_3(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_5::<TupleInputFeedbackVectorHandle, Input, Input, i32, Input, TaggedTaggedIndex>(
        &raw mut args_tuple_without_context,
    );
    let mut stack_args = tuple_drop_tuple_ref::<
        TupleInputFeedbackVectorHandle,
        Handle<FeedbackVector>,
        transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
        5,
    >(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args =
        tuple_head::<TupleI32IotaViewTransformViewArgsNoSpreadClosure, Handle<FeedbackVector>>(&raw mut stack_args);
    let vararg_stack_args = tuple_drop::<
        TupleI32IotaViewTransformViewArgsNoSpreadClosure,
        transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
        1,
    >(&raw mut stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if matches!(ConstructWithSpreadWithFeedbackDescriptor::STACK_ARGUMENT_ORDER, StackArgumentOrder::Default) {
        push_arguments_for_builtin::<
            Handle<FeedbackVector>,
            ConstructWithSpreadWithFeedbackDescriptor,
            { ConstructWithSpreadWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, fixed_stack_args);
        push_arguments_for_builtin::<
            transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
            ConstructWithSpreadWithFeedbackDescriptor,
            { ConstructWithSpreadWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, vararg_stack_args);
    } else {
        push_arguments_for_builtin::<
            transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
            ConstructWithSpreadWithFeedbackDescriptor,
            { ConstructWithSpreadWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, vararg_stack_args);
        push_arguments_for_builtin::<
            Handle<FeedbackVector>,
            ConstructWithSpreadWithFeedbackDescriptor,
            { ConstructWithSpreadWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, fixed_stack_args);
    }
    tuple_for_each_with_index_tuple_ref::<
        Input,
        Input,
        i32,
        Input,
        TaggedTaggedIndex,
        MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback,
    >(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback { masm: &raw mut masm },
    );
    // Set the context last (to avoid clobbering).
}

pub trait MoveArgumentsForBuiltin_5<Args1, Args3, Args5, Args6, const BUILTIN: i32, T>: Sized {
    unsafe fn move_arguments_for_builtin(
        masm: *mut MaglevAssembler,
        args: *mut Input,
        args_3: *mut Args1,
        args_4: *mut Input,
        args_5: *mut Args3,
        args_6: *mut Args3,
        args_7: *mut Args5,
        args_8: *mut Args6,
    );
}

pub unsafe fn move_arguments_for_builtin_i32(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut i32,
    args_6: *mut i32,
    args_7: *mut Handle<FeedbackVector>,
    args_8: *mut TransformViewArgsFromToClosure_5,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = TupleInputMoveI32I32::new_0(args, args_3, args_4, args_5, args_6, args_7, args_8);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        tuple_drop_input::<Input, i32, Handle<FeedbackVector>, TransformViewArgsFromToClosure_5>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_4::<TupleInputI32, Input, Input, i32, i32>(&raw mut args_tuple_without_context);
    let mut stack_args =
        tuple_drop_tuple_ref::<TupleInputI32, Handle<FeedbackVector>, TransformViewArgsFromToClosure_5, 4>(
            &raw mut args_tuple_without_context,
        );
    // Split stack args into fixed and variable.
    let fixed_stack_args =
        tuple_head::<TupleI32IotaViewTransformViewArgsFromToClosure, Handle<FeedbackVector>>(&raw mut stack_args);
    let vararg_stack_args =
        tuple_drop::<TupleI32IotaViewTransformViewArgsFromToClosure, TransformViewArgsFromToClosure_5, 1>(
            &raw mut stack_args,
        );
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if matches!(ConstructWithFeedbackDescriptor::STACK_ARGUMENT_ORDER, StackArgumentOrder::Default) {
        push_arguments_for_builtin::<
            Handle<FeedbackVector>,
            ConstructWithFeedbackDescriptor,
            { ConstructWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, fixed_stack_args);
        push_arguments_for_builtin::<
            TransformViewArgsFromToClosure_5,
            ConstructWithFeedbackDescriptor,
            { ConstructWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
            { FIXED_INPUT_COUNT_3 },
        >(masm, vararg_stack_args);
    } else {
        push_arguments_for_builtin::<
            TransformViewArgsFromToClosure_5,
            ConstructWithFeedbackDescriptor,
            { ConstructWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
            { FIXED_INPUT_COUNT_3 },
        >(masm, vararg_stack_args);
        push_arguments_for_builtin::<
            Handle<FeedbackVector>,
            ConstructWithFeedbackDescriptor,
            { ConstructWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, fixed_stack_args);
    }
    tuple_for_each_with_index_tuple_ref_2::<Input, i32, i32, MoveArgumentsForBuiltinClosureConstructWithFeedback, ()>(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosureConstructWithFeedback { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_ref<T: Copy, const BUILTIN: i32>(mut masm: *mut MaglevAssembler, args: *mut T)
where
    MoveArgumentsForBuiltinClosure_5<BUILTIN, *mut T>: Call_3<T, *const T, (), 0>,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple::<*mut T>::from_t(args);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_tuple_ref_0_2::<T>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head::<tuple<T>, T>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_ref_4::<T, MoveArgumentsForBuiltinClosure_5<BUILTIN, *mut T>, ()>(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosure_5::<BUILTIN, *mut T> { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub trait MoveArgumentsForBuiltin_6<T, const BUILTIN: i32, Args0, U>: Sized {
    unsafe fn move_arguments_for_builtin(masm: *mut MaglevAssembler, args: *mut T);
}

pub unsafe fn move_arguments_for_builtin_input_3<Args1: Copy, Args5: Copy, T: Copy, const BUILTIN: i32>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut Args1,
    args_4: *mut Input,
    args_5: *mut Input,
    args_6: *mut Input,
    args_7: *mut Args5,
    args_8: *mut Handle<FeedbackVector>,
) where
    *const tuple_6<Args1, Input, Input, Input, Args5>: TupleForEachWithIndexImpl<
            MoveArgumentsForBuiltinClosureInput<BUILTIN, Args1, Input, Args5, Handle<FeedbackVector>>,
            *mut MoveArgumentsForBuiltinClosureInput<BUILTIN, Args1, Input, Args5, Handle<FeedbackVector>>,
        >,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_10::<
        *mut Input,
        *mut Args1,
        *mut Input,
        *mut Input,
        *mut Input,
        *mut Args5,
        *mut Handle<FeedbackVector>,
        TupleImpl0<*mut Input, *mut Args1, *mut Input, *mut Input, *mut Input, *mut Args5, *mut Handle<FeedbackVector>>,
    >::new_0(args, args_3, args_4, args_5, args_6, args_7, args_8);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        tuple_drop_input::<Args1, Input, Args5, Handle<FeedbackVector>>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_5::<
        tuple_9<
            Args1,
            Input,
            Input,
            Input,
            Args5,
            Handle<FeedbackVector>,
            TupleImpl1_2<Args1, Input, Input, Input, Args5, Handle<FeedbackVector>>,
        >,
        Args1,
        Input,
        Input,
        Input,
        Args5,
    >(&raw mut args_tuple_without_context);
    let mut stack_args = tuple_drop::<
        tuple_9<
            Args1,
            Input,
            Input,
            Input,
            Args5,
            Handle<FeedbackVector>,
            TupleImpl1_2<Args1, Input, Input, Input, Args5, Handle<FeedbackVector>>,
        >,
        Handle<FeedbackVector>,
        5,
    >(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head::<tuple<Handle<FeedbackVector>>, Handle<FeedbackVector>>(&raw mut stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if matches!(STACK_ARGUMENT_ORDER, StackArgumentOrder::Default) {
        push_arguments_for_builtin::<Handle<FeedbackVector>, T, { STACK_ARGUMENT_ORDER as i32 }, 0>(
            masm,
            fixed_stack_args,
        );
    } else {
        push_arguments_for_builtin::<Handle<FeedbackVector>, T, { STACK_ARGUMENT_ORDER as i32 }, 0>(
            masm,
            fixed_stack_args,
        );
    }
    tuple_for_each_with_index_tuple_ref::<
        Args1,
        Input,
        Input,
        Input,
        Args5,
        MoveArgumentsForBuiltinClosureInput<BUILTIN, Args1, Input, Args5, Handle<FeedbackVector>>,
    >(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosureInput::<BUILTIN, Args1, Input, Args5, Handle<FeedbackVector>> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_tagged_index<
    T: Copy,
    U: Copy,
    Args3: Copy,
    const BUILTIN: i32,
    Args1: Copy,
    Args2: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_3: *mut T,
    args_4: *mut U,
    args_5: *mut Args3,
    args_6: *mut TaggedTaggedIndex,
    args_7: *mut Handle<FeedbackVector>,
) where
    *const tuple_6<T, U, Args3, TaggedTaggedIndex, Handle<FeedbackVector>>: TupleForEachWithIndexImpl<
            MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Args1, Args2, Args3>,
            *mut MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Args1, Args2, Args3>,
        >,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_9::<
        *mut Input,
        *mut T,
        *mut U,
        *mut Args3,
        *mut TaggedTaggedIndex,
        *mut Handle<FeedbackVector>,
        TupleImpl1_2<*mut Input, *mut T, *mut U, *mut Args3, *mut TaggedTaggedIndex, *mut Handle<FeedbackVector>>,
    >::new_0(args, args_3, args_4, args_5, args_6, args_7);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_input_2::<T, U, Args3>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_5::<
        tuple_6<T, U, Args3, TaggedTaggedIndex, Handle<FeedbackVector>>,
        T,
        U,
        Args3,
        TaggedTaggedIndex,
        Handle<FeedbackVector>,
    >(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_ref::<
        T,
        U,
        Args3,
        TaggedTaggedIndex,
        Handle<FeedbackVector>,
        MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Args1, Args2, Args3>,
    >(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosureTaggedIndex::<BUILTIN, Args1, Args2, Args3> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_register<const BUILTIN: i32>(
    mut masm: *mut MaglevAssembler,
    args: *mut Register,
    args_3: *mut Register,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_2::<*mut Register, *mut Register>::with_t(args, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        tuple_drop_tuple_ref::<tuple_2<*mut Register, *mut Register>, Register, Register, 0>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_2::<Register, Register>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_ref_3::<
        Register,
        Register,
        MoveArgumentsForBuiltinClosure_4<BUILTIN, *mut Register, *mut Register>,
        (),
        1,
    >(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosure_4::<BUILTIN, *mut Register, *mut Register> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_input<const BUILTIN: i32, T: Copy>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple::<*mut Input>::from_u_2(args);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_tuple_ref_0_2::<Input>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head::<tuple<Input>, Input>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_input_12::<MoveArgumentsForBuiltinClosure_5<BUILTIN, Input>, T>(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosure_5::<BUILTIN, Input> { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_register_string_substring(
    mut masm: *mut MaglevAssembler,
    args: *mut Register,
    args_3: *mut Register,
    args_4: *mut Register,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = TupleRegisterRefRegisterRegister::with_t(args, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_tuple_ref_0::<Register, Register, Register>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3_tuple_ref::<Register, Register, Register>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index::<
        Register,
        Register,
        Register,
        MoveArgumentsForBuiltinClosureStringSubstring,
        StringSubstringDescriptor,
        1,
        2,
    >(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosureStringSubstring { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

impl<Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy, const BUILTIN: i32, T: Copy>
    MoveArgumentsForBuiltin_2<Handle<NativeContext>, Args1, Args2, Args3, *mut Args4, BUILTIN, Args1, Args4, T, ()>
    for *mut MaglevAssembler
where
    *mut tuple_4<Args1, Args2, Args3, Args4>: TupleForEachWithIndex_2<
            MoveArgumentsForBuiltinClosure<BUILTIN, Handle<NativeContext>, Args1, Args2, Args3, Args4>,
            T,
        >,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: *mut Handle<NativeContext>,
        args_3: *mut Args1,
        args_4: *mut Args2,
        args_5: *mut Args3,
        args_6: *mut Args4,
    ) {
        move_arguments_for_builtin_native_context::<Args1, Args2, Args3, Args4, BUILTIN, T>(
            masm, args, args_3, args_4, args_5, args_6,
        )
    }
}

impl<const BUILTIN: i32, T: Copy>
    MoveArgumentsForBuiltin<
        Handle<NativeContext>,
        Input,
        Input,
        BUILTIN,
        Handle<NativeContext>,
        Input,
        Input,
        T,
        0,
        0,
        (),
    > for *mut MaglevAssembler
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: *mut Handle<NativeContext>,
        args_3: *mut Input,
        args_4: *mut Input,
    ) {
        move_arguments_for_builtin_native_context_2::<BUILTIN, T>(masm, args, args_3, args_4)
    }
}

impl<T: Copy, const BUILTIN: i32, Args1: Copy, U: Copy>
    MoveArgumentsForBuiltin_3<Handle<NativeContext>, T, BUILTIN, Handle<NativeContext>, Args1, U, 0, 0, ()>
    for *mut MaglevAssembler
where
    *mut tuple<T>: TupleForEachWithIndex_3<MoveArgumentsForBuiltinClosure_4<BUILTIN, Handle<NativeContext>, Args1>, U>,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: *mut Handle<NativeContext>, args_3: *mut T) {
        move_arguments_for_builtin_native_context_3::<T, BUILTIN, Args1, U>(masm, args, args_3)
    }
}

impl<T: Copy, U: Copy, const BUILTIN: i32, Args1: Copy, V: Copy>
    MoveArgumentsForBuiltin_4<Handle<NativeContext>, T, i32, Handle<U>, BUILTIN, Args1, V> for *mut MaglevAssembler
where
    *mut tuple_3<T, i32, Handle<U>>: TupleForEachWithIndex<
            MoveArgumentsForBuiltinClosure_3<BUILTIN, Handle<NativeContext>, Args1, i32, Handle<U>>,
            V,
        >,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: *mut Handle<NativeContext>,
        args_3: *mut T,
        args_4: *mut i32,
        args_5: *mut Handle<U>,
    ) {
        move_arguments_for_builtin_maglev_assembler_native_context::<T, U, BUILTIN, Args1, V>(
            masm, args, args_3, args_4, args_5,
        )
    }
}

impl<Args1: Copy, Args2: Copy, Args3: Copy, const BUILTIN: i32, T: Copy>
    MoveArgumentsForBuiltin_4<Input, Args1, Args2, Args3, BUILTIN, Args1, T> for *mut MaglevAssembler
where
    *mut tuple_3<Args1, Args2, Args3>:
        TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_3<BUILTIN, Input, Args1, Args2, Args3>, T>,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: *mut Input,
        args_3: *mut Args1,
        args_4: *mut Args2,
        args_5: *mut Args3,
    ) {
        move_arguments_for_builtin_maglev_assembler_input::<Args1, Args2, Args3, BUILTIN, T>(
            masm, args, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy, const M: usize, const K: usize, X: Copy>
    MoveArgumentsForBuiltin<Input, T, U, N, Input, T, V, W, M, K, X> for *mut MaglevAssembler
where
    *mut tuple_3<*mut Input, *mut T, *mut U>: TupleDrop<W, M>,
    *mut W: TupleHead<W, K> + TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<N, Input, T, V>, X>,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: *mut Input, args_3: *mut T, args_4: *mut U) {
        move_arguments_for_builtin::<Input, T, U, W, M, K, N, Input, T, V, X>(masm, args, args_3, args_4)
    }
}

impl MoveArgumentsForBuiltin<Register, Register, i32, 1421, *mut Register, *mut Register, i32, (), 0, 0, ()>
    for *mut MaglevAssembler
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: *mut Register, args_3: *mut Register, args_4: *mut i32) {
        move_arguments_for_builtin::<
            Register,
            Register,
            i32,
            TupleRegisterRegister,
            0,
            3,
            1421,
            *mut Register,
            *mut Register,
            i32,
            DetachContextCellDescriptor,
        >(masm, args, args_3, args_4)
    }
}

impl<const N: i32, T: Copy>
    MoveArgumentsForBuiltin<Register, i32, Register, N, Register, i32, *mut Register, T, 0, 0, ()>
    for *mut MaglevAssembler
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: *mut Register, args_3: *mut i32, args_4: *mut Register) {
        move_arguments_for_builtin::<Register, i32, Register, TupleI32Register, 0, 3, N, Register, i32, *mut Register, T>(
            masm, args, args_3, args_4,
        )
    }
}

impl
    MoveArgumentsForBuiltin_2<
        Input,
        Input,
        i32,
        Input,
        *mut transform_view<CallWithSpreadArgsNoSpreadClosure>,
        34,
        Input,
        transform_view<CallWithSpreadArgsNoSpreadClosure>,
        (),
        (),
    > for *mut MaglevAssembler
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Input,
        args_6: *mut transform_view<CallWithSpreadArgsNoSpreadClosure>,
    ) {
        move_arguments_for_builtin_i32_iota_view_transform_view(masm, args, args_3, args_4, args_5, args_6)
    }
}

impl<Args1: Copy, const BUILTIN: i32, T: Copy, const N: usize, const M: usize, U: Copy>
    MoveArgumentsForBuiltin_3<Input, Args1, BUILTIN, Input, Args1, T, N, M, U> for *mut MaglevAssembler
where
    *mut tuple_2<*mut Input, *mut Args1>: TupleDrop<T, N>,
    *mut T: TupleHead<T, M> + TupleForEachWithIndex_3<MoveArgumentsForBuiltinClosure_4<BUILTIN, Input, Args1>, U>,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: *mut Input, args_3: *mut Args1) {
        move_arguments_for_builtin_move::<Args1, T, N, M, BUILTIN, U>(masm, args, args_3)
    }
}

impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy>
    MoveArgumentsForBuiltin_2<Input, Input, Input, i32, T, N, Input, U, V, W> for *mut MaglevAssembler
where
    *const tuple_6<*mut Input, *mut Input, *mut Input, *mut i32, T>: TupleSliceImpl_3<Input, Input, i32, V>,
    *const tuple_4<Input, Input, i32, V>: TupleForEachWithIndexImpl_2<
            MoveArgumentsForBuiltinClosure<N, Input, Input, Input, i32, U>,
            *mut MoveArgumentsForBuiltinClosure<N, Input, Input, Input, i32, U>,
            W,
        >,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: *mut Input,
        args_3: *mut Input,
        args_4: *mut Input,
        args_5: *mut i32,
        args_6: T,
    ) {
        move_arguments_for_builtin_input_2::<Input, Input, i32, T, V, N, Input, U, W>(
            masm, args, args_3, args_4, args_5, args_6,
        )
    }
}

impl<T: Copy, U: Copy, const N: i32, V: Copy>
    MoveArgumentsForBuiltin_2<
        Input,
        T,
        U,
        TaggedTaggedIndex,
        *mut Handle<FeedbackVector>,
        N,
        V,
        Handle<FeedbackVector>,
        (),
        (),
    > for *mut MaglevAssembler
where
    *mut tuple_4<T, U, TaggedTaggedIndex, Handle<FeedbackVector>>: TupleForEachWithIndex_2<
            MoveArgumentsForBuiltinClosure<N, Input, V, U, TaggedTaggedIndex, Handle<FeedbackVector>>,
            (),
        >,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: *mut Input,
        args_3: *mut T,
        args_4: *mut U,
        args_5: *mut TaggedTaggedIndex,
        args_6: *mut Handle<FeedbackVector>,
    ) {
        move_arguments_for_builtin_input_2::<
            T,
            U,
            TaggedTaggedIndex,
            *mut Handle<FeedbackVector>,
            Handle<FeedbackVector>,
            N,
            V,
            Handle<FeedbackVector>,
            (),
        >(masm, args, args_3, args_4, args_5, args_6)
    }
}

impl MoveArgumentsForBuiltin_5<Input, i32, Handle<FeedbackVector>, TransformViewArgsFromToClosure_5, 60, ()>
    for *mut MaglevAssembler
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: *mut Input,
        args_3: *mut Input,
        args_4: *mut Input,
        args_5: *mut i32,
        args_6: *mut i32,
        args_7: *mut Handle<FeedbackVector>,
        args_8: *mut TransformViewArgsFromToClosure_5,
    ) {
        move_arguments_for_builtin_i32(masm, args, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl<T: Copy, const BUILTIN: i32> MoveArgumentsForBuiltin_6<T, BUILTIN, *mut T, ()> for *mut MaglevAssembler
where
    MoveArgumentsForBuiltinClosure_5<BUILTIN, *mut T>: Call_3<T, *const T, (), 0>,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: *mut T) {
        move_arguments_for_builtin_ref::<T, BUILTIN>(masm, args)
    }
}

impl<Args1: Copy, Args5: Copy, const BUILTIN: i32, T: Copy>
    MoveArgumentsForBuiltin_5<Args1, Input, Args5, Handle<FeedbackVector>, BUILTIN, T> for *mut MaglevAssembler
where
    *const tuple_6<Args1, Input, Input, Input, Args5>: TupleForEachWithIndexImpl<
            MoveArgumentsForBuiltinClosureInput<BUILTIN, Args1, Input, Args5, Handle<FeedbackVector>>,
            *mut MoveArgumentsForBuiltinClosureInput<BUILTIN, Args1, Input, Args5, Handle<FeedbackVector>>,
        >,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: *mut Input,
        args_3: *mut Args1,
        args_4: *mut Input,
        args_5: *mut Input,
        args_6: *mut Input,
        args_7: *mut Args5,
        args_8: *mut Handle<FeedbackVector>,
    ) {
        move_arguments_for_builtin_input_3::<Args1, Args5, T, BUILTIN>(
            masm, args, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl<const BUILTIN: i32>
    MoveArgumentsForBuiltin_3<Register, Register, BUILTIN, *mut Register, *mut Register, (), 0, 0, ()>
    for *mut MaglevAssembler
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: *mut Register, args_3: *mut Register) {
        move_arguments_for_builtin_register::<BUILTIN>(masm, args, args_3)
    }
}

impl<const BUILTIN: i32, T: Copy> MoveArgumentsForBuiltin_6<Input, BUILTIN, Input, T> for *mut MaglevAssembler {
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: *mut Input) {
        move_arguments_for_builtin_input::<BUILTIN, T>(masm, args)
    }
}

impl
    MoveArgumentsForBuiltin<Register, Register, Register, 82, *mut Register, *mut Register, *mut Register, (), 0, 0, ()>
    for *mut MaglevAssembler
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: *mut Register,
        args_3: *mut Register,
        args_4: *mut Register,
    ) {
        move_arguments_for_builtin_register_string_substring(masm, args, args_3, args_4)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltinClosureTaggedIndex<const BUILTIN: i32, Args1, Args2, Args3> {
    pub masm: *mut *mut MaglevAssembler,
    pub _of: std::marker::PhantomData<(Args1, Args2, Args3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltinClosure<const BUILTIN: i32, Args0, Args1, Args2, Args3, Args4> {
    pub masm: *mut *mut MaglevAssembler,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2, Args3, Args4)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltinClosure_2<const BUILTIN: i32, Args0, Args1, Args2> {
    pub masm: *mut *mut MaglevAssembler,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltinClosure_5<const BUILTIN: i32, Args0> {
    pub masm: *mut *mut MaglevAssembler,
    pub _of: std::marker::PhantomData<Args0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltinClosure_3<const BUILTIN: i32, Args0, Args1, Args2, Args3> {
    pub masm: *mut *mut MaglevAssembler,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2, Args3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback {
    pub masm: *mut *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltinClosure_4<const BUILTIN: i32, Args0, Args1> {
    pub masm: *mut *mut MaglevAssembler,
    pub _of: std::marker::PhantomData<(Args0, Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltinClosureInput<const BUILTIN: i32, Args1, Args3, Args5, Args6> {
    pub masm: *mut *mut MaglevAssembler,
    pub _of: std::marker::PhantomData<(Args1, Args3, Args5, Args6)>,
}

impl<const BUILTIN: i32, Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy>
    MoveArgumentsForBuiltinClosure_3<BUILTIN, Args0, Args1, Args2, Args3>
{
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize>(this: *const Self, arg: T, index: integral_constant<usize>)
    where
        U: Registers<3>,
        MaglevAssembler: Move<Register, T>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter_i32_3(index.to_usize::<N>() as i32);
        <MaglevAssembler as Move<Register, T>>::move_(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args0: Copy, Args1: Copy, Args2: Copy, T: Copy>
    MoveArgumentsForBuiltinClosure_3<BUILTIN, Args0, Args1, Args2, Handle<T>>
{
    #[inline]
    pub unsafe fn call_handle<U: Copy, V: Copy, const N: usize>(
        this: *const Self,
        arg: Handle<U>,
        index: integral_constant<usize>,
    ) where
        V: Registers<3>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<V>::get_register_parameter_i32_3(index.to_usize::<N>() as i32);
        MaglevAssembler::move_register_heap_object(*(*this).masm, target, Handle::<HeapObject>::from_handle::<U>(arg));
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy>
    MoveArgumentsForBuiltinClosure<BUILTIN, Args0, Args1, Args2, Args3, Args4>
{
    #[inline]
    pub unsafe fn call_handle<T: Copy, U: Copy, const N: usize>(
        this: *const Self,
        arg: Handle<T>,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter(index.to_usize::<N>() as i32);
        MaglevAssembler::move_register_heap_object(*(*this).masm, target, Handle::<HeapObject>::from_handle::<T>(arg));
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize>(this: *const Self, arg: T, index: integral_constant<usize>)
    where
        MaglevAssembler: Move<Register, T>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter(index.to_usize::<N>() as i32);
        <MaglevAssembler as Move<Register, T>>::move_(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_input<T: Copy, const N: usize>(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<T>::get_register_parameter(index.to_usize::<N>() as i32);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltinClosureToNumber {
    #[inline]
    pub unsafe fn call_to_number(this: *const Self, arg: Register, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<TypeConversionDescriptor>::get_register_parameter_i32(
            index.to_usize::<0>() as i32,
        );
        MaglevAssembler::move_register_register(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args0: Copy, Args1: Copy> MoveArgumentsForBuiltinClosure_4<BUILTIN, Args0, Args1> {
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, const N: usize>(this: *const Self, arg: T, index: integral_constant<usize>)
    where
        MaglevAssembler: Move<Register, T>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter(index.to_usize::<N>() as i32);
        <MaglevAssembler as Move<Register, T>>::move_(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<T>::get_register_parameter(index.to_usize::<0>() as i32);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args0: Copy, Args2: Copy, Args3: Copy>
    MoveArgumentsForBuiltinClosure_3<BUILTIN, Args0, Input, Args2, Args3>
{
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, const N: usize>(this: *const Self, arg: T, index: integral_constant<usize>)
    where
        MaglevAssembler: Move<Register, T>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter(index.to_usize::<N>() as i32);
        <MaglevAssembler as Move<Register, T>>::move_(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_input<T: Copy, const N: usize>(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<T>::get_register_parameter(index.to_usize::<N>() as i32);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args0: Copy, Args2: Copy, T: Copy>
    MoveArgumentsForBuiltinClosure_3<BUILTIN, Args0, Input, Args2, Handle<T>>
{
    #[inline]
    pub unsafe fn call_handle_2<U: Copy>(this: *const Self, arg: Handle<T>, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter(index.to_usize::<2>() as i32);
        MaglevAssembler::move_register_heap_object(*(*this).masm, target, Handle::<HeapObject>::from_handle::<T>(arg));
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args0: Copy, Args1: Copy, Args2: Copy>
    MoveArgumentsForBuiltinClosure_2<BUILTIN, Args0, Args1, Args2>
{
    #[inline]
    pub unsafe fn call<T: Copy, const N: usize>(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<T>::get_register_parameter(index.to_usize::<N>() as i32);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, const N: usize>(this: *const Self, arg: T, index: integral_constant<usize>)
    where
        MaglevAssembler: Move<Register, T>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter(index.to_usize::<N>() as i32);
        <MaglevAssembler as Move<Register, T>>::move_(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltinClosure_5<135, *mut Register> {
    #[inline]
    pub unsafe fn call_register(this: *const Self, arg: Register, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<CopyFastSmiOrObjectElementsDescriptor>::get_register_parameter(
            index.to_usize::<0>() as i32,
        );
        MaglevAssembler::move_register_register(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32> MoveArgumentsForBuiltinClosure_4<BUILTIN, *mut Register, *mut Register> {
    #[inline]
    pub unsafe fn call_register<const N: usize>(this: *const Self, arg: Register, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<GrowArrayElementsDescriptor>::get_register_parameter_i32_2(
            index.to_usize::<N>() as i32,
        );
        MaglevAssembler::move_register_register(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltinClosure_5<134, *mut XMMRegister> {
    #[inline]
    pub unsafe fn call_xmm_register(this: *const Self, arg: XMMRegister, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<NewHeapNumberDescriptor>::get_double_register_parameter(
            index.to_usize::<0>() as i32,
        );
        MaglevAssembler::move_xmm_register_xmm_register_xmm_register(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32> MoveArgumentsForBuiltinClosure_5<BUILTIN, Input> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<T>::get_register_parameter(index.to_usize::<0>() as i32);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltinClosureForInNext {
    #[inline]
    pub unsafe fn call_for_in_next(this: *const Self, arg: i32, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target =
            StaticCallInterfaceDescriptor::<ForInNextDescriptor>::get_register_parameter(index.to_usize::<0>() as i32);
        MaglevAssembler::move_register_i32(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<ForInNextDescriptor>::get_register_parameter(index.to_usize::<N>() as i32);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, T: Copy, Args2: Copy> MoveArgumentsForBuiltinClosure_2<BUILTIN, Input, Handle<T>, Args2> {
    #[inline]
    pub unsafe fn call_handle<U: Copy, V: Copy, const N: usize>(
        this: *const Self,
        arg: Handle<U>,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<V>::get_register_parameter(index.to_usize::<N>() as i32);
        MaglevAssembler::move_register_heap_object(*(*this).masm, target, Handle::<HeapObject>::from_handle::<U>(arg));
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args1: Copy, Args2: Copy>
    MoveArgumentsForBuiltinClosure<BUILTIN, Input, Args1, Args2, TaggedTaggedIndex, Handle<FeedbackVector>>
{
    #[inline]
    pub unsafe fn call_handle_2<T: Copy, U: Copy, const N: usize>(
        this: *const Self,
        arg: Handle<T>,
        index: integral_constant<usize>,
    ) where
        U: Registers<4>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter_i32_4(index.to_usize::<N>() as i32);
        MaglevAssembler::move_register_heap_object(*(*this).masm, target, Handle::<HeapObject>::from_handle::<T>(arg));
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy>
    MoveArgumentsForBuiltinClosure<BUILTIN, Input, Args1, Args2, Args3, Args4>
{
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, const N: usize>(this: *const Self, arg: T, index: integral_constant<usize>)
    where
        U: Registers<4>,
        MaglevAssembler: Move<Register, T>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter_i32_4(index.to_usize::<N>() as i32);
        <MaglevAssembler as Move<Register, T>>::move_(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_input_2<T: Copy, const N: usize>(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) where
        T: Registers<4>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<T>::get_register_parameter_i32_4(index.to_usize::<N>() as i32);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args1: Copy, Args2: Copy, Args3: Copy>
    MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Args1, Args2, Args3>
{
    #[inline]
    pub unsafe fn call_handle<T: Copy, U: Copy, const N: usize>(
        this: *const Self,
        arg: Handle<T>,
        index: integral_constant<usize>,
    ) where
        U: Registers<5>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter_i32_6(index.to_usize::<N>() as i32);
        MaglevAssembler::move_register_heap_object(*(*this).masm, target, Handle::<HeapObject>::from_handle::<T>(arg));
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, const N: usize>(this: *const Self, arg: T, index: integral_constant<usize>)
    where
        U: Registers<5>,
        MaglevAssembler: Move<Register, T>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter_i32_6(index.to_usize::<N>() as i32);
        <MaglevAssembler as Move<Register, T>>::move_(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32> MoveArgumentsForBuiltinClosure_3<BUILTIN, Input, Input, i32, i32> {
    #[inline]
    pub unsafe fn call_input_2(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<CallForwardVarargsDescriptor>::get_register_parameter_i32_3(
            index.to_usize::<0>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltinClosureCallWithSpread {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<CallWithSpreadDescriptor>::get_register_parameter_i32_3(
            index.to_usize::<1>() as i32,
        );
        MaglevAssembler::move_register_i32(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_input_3<const N: usize>(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<CallWithSpreadDescriptor>::get_register_parameter_i32_3(
            index.to_usize::<N>() as i32
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32> MoveArgumentsForBuiltinClosure_2<BUILTIN, Input, Input, *mut u32> {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, arg: u32, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<CallTrampolineDescriptor>::get_register_parameter_i32_2(
            index.to_usize::<1>() as i32,
        );
        MaglevAssembler::move_register_u32(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args2: Copy> MoveArgumentsForBuiltinClosure_2<BUILTIN, Input, Input, Args2> {
    #[inline]
    pub unsafe fn call_input<T: Copy, const N: usize>(
        this: *const Self,
        arg: *const Input,
        index: integral_constant<usize>,
    ) where
        T: Registers<2>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<T>::get_register_parameter_i32_2(index.to_usize::<N>() as i32);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args2: Copy, Args3: Copy>
    MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Input, Args2, Args3>
{
    #[inline]
    pub unsafe fn call<T: Copy, const N: usize>(this: *const Self, arg: *const Input, index: integral_constant<usize>)
    where
        T: Registers<5>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<T>::get_register_parameter_i32_6(index.to_usize::<N>() as i32);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltinClosureConstructWithFeedback {
    #[inline]
    pub unsafe fn call_i32<const N: usize>(this: *const Self, arg: i32, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<ConstructWithFeedbackDescriptor>::get_register_parameter_i32_5(
            index.to_usize::<N>() as i32,
        );
        MaglevAssembler::move_register_i32(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_input<const N: usize>(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<ConstructWithFeedbackDescriptor>::get_register_parameter_i32_5(
            index.to_usize::<N>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback {
    #[inline]
    pub unsafe fn call_2<T: Copy, const N: usize>(this: *const Self, arg: T, index: integral_constant<usize>)
    where
        MaglevAssembler: Move<Register, T>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<ConstructWithSpreadWithFeedbackDescriptor>::get_register_parameter(
            index.to_usize::<N>() as i32,
        );
        <MaglevAssembler as Move<Register, T>>::move_(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<ConstructWithSpreadWithFeedbackDescriptor>::get_register_parameter(
            index.to_usize::<N>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltinClosureDefineKeyedOwnIC {
    #[inline]
    pub unsafe fn call_define_keyed_own_ic(this: *const Self, arg: TaggedTaggedIndex, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<DefineKeyedOwnWithVectorDescriptor>::get_register_parameter_i32_6(
            index.to_usize::<4>() as i32,
        );
        MaglevAssembler::move_register_tagged_index(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_input<const N: usize>(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<DefineKeyedOwnWithVectorDescriptor>::get_register_parameter_i32_6(
            index.to_usize::<N>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

pub type MoveArgumentsForBuiltinClosureLoadSuperICRegister =
    MoveArgumentsForBuiltinClosureTaggedIndex<461, *mut Register, *mut Register, Handle<Name>>;

pub type MoveArgumentsForBuiltinClosureLoadICRegister =
    MoveArgumentsForBuiltinClosure<437, Input, *mut Register, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>;

pub type MoveArgumentsForBuiltinClosureKeyedStoreIC =
    MoveArgumentsForBuiltinClosureTaggedIndex<484, Input, Input, Input>;

pub type MoveArgumentsForBuiltinClosureStringIndexOf = MoveArgumentsForBuiltinClosure_2<1423, Input, Input, Input>;

pub type MoveArgumentsForBuiltinClosureStoreIC =
    MoveArgumentsForBuiltinClosureTaggedIndex<473, Input, Handle<Name>, Input>;

pub type MoveArgumentsForBuiltinClosureBigIntBitwiseXorNoThrow =
    MoveArgumentsForBuiltinClosure_2<1039, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureBigIntBitwiseOrNoThrow =
    MoveArgumentsForBuiltinClosure_2<1037, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureIncrementWithFeedback =
    MoveArgumentsForBuiltinClosure_3<700, Handle<NativeContext>, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureKeyedLoadIC =
    MoveArgumentsForBuiltinClosure<463, Input, Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>;

pub type MoveArgumentsForBuiltinClosureDivideWithFeedback =
    MoveArgumentsForBuiltinClosure<623, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureFastNewClosure =
    MoveArgumentsForBuiltinClosure_2<64, Input, Handle<SharedFunctionInfo>, Handle<FeedbackCell>>;

pub type MoveArgumentsForBuiltinClosureStringSubstring =
    MoveArgumentsForBuiltinClosure_2<82, *mut Register, *mut Register, *mut Register>;

pub type MoveArgumentsForBuiltinClosureGreaterThanWithEmbeddedFeedback =
    MoveArgumentsForBuiltinClosure<678, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureFastNewFunctionContextEval =
    MoveArgumentsForBuiltinClosure_2<1066, Input, Handle<ScopeInfo>, u32>;

pub type MoveArgumentsForBuiltinClosureExponentiateWithFeedback =
    MoveArgumentsForBuiltinClosure<625, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureToNumber =
    MoveArgumentsForBuiltinClosure_4<140, Handle<NativeContext>, *mut Register>;

pub type MoveArgumentsForBuiltinClosureLoadICInput =
    MoveArgumentsForBuiltinClosure<437, Input, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>;

pub type MoveArgumentsForBuiltinClosureBigIntBitwiseAndNoThrow =
    MoveArgumentsForBuiltinClosure_2<1035, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureGrowFastSmiOrObjectElements =
    MoveArgumentsForBuiltinClosure_4<137, *mut Register, *mut Register>;

pub type MoveArgumentsForBuiltinClosureLoadSuperICInput =
    MoveArgumentsForBuiltinClosureTaggedIndex<461, Input, Input, Handle<Name>>;

pub type MoveArgumentsForBuiltinClosureDetachContextCell =
    MoveArgumentsForBuiltinClosure_2<1421, *mut Register, *mut Register, i32>;

pub type MoveArgumentsForBuiltinClosureModulusWithFeedback =
    MoveArgumentsForBuiltinClosure<624, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureFastNewFunctionContextFunction =
    MoveArgumentsForBuiltinClosure_2<1067, Input, Handle<ScopeInfo>, u32>;

pub type MoveArgumentsForBuiltinClosureLoadGlobalIC =
    MoveArgumentsForBuiltinClosure_3<501, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>;

pub type MoveArgumentsForBuiltinClosureBigIntEqual =
    MoveArgumentsForBuiltinClosure_2<1045, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureToString = MoveArgumentsForBuiltinClosure_4<1051, Input, Input>;

pub type MoveArgumentsForBuiltinClosureCallForwardVarargs =
    MoveArgumentsForBuiltinClosure_3<39, Input, Input, i32, i32>;

pub type MoveArgumentsForBuiltinClosureGetTemplateObject = MoveArgumentsForBuiltinClosure<
    1128,
    Handle<NativeContext>,
    Handle<SharedFunctionInfo>,
    Input,
    i32,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureStringEqualInput = MoveArgumentsForBuiltinClosure_2<74, Input, Input, Register>;

pub type MoveArgumentsForBuiltinClosureShiftRightWithFeedback =
    MoveArgumentsForBuiltinClosure<630, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureCallApiCallbackOptimized = MoveArgumentsForBuiltinClosure_3<
    121,
    Handle<NativeContext>,
    *mut ExternalReference,
    i32,
    Handle<FunctionTemplateInfo>,
>;

pub type MoveArgumentsForBuiltinClosureToObjectInput = MoveArgumentsForBuiltinClosure_4<1089, Input, Input>;

pub type MoveArgumentsForBuiltinClosureCallReceiverIsNotNullOrUndefined =
    MoveArgumentsForBuiltinClosure_2<21, Input, Input, *mut u32>;

pub type MoveArgumentsForBuiltinClosureMultiplyWithFeedback =
    MoveArgumentsForBuiltinClosure<622, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureDeleteProperty =
    MoveArgumentsForBuiltinClosure_3<191, Input, Input, Input, TaggedSmi>;

pub type MoveArgumentsForBuiltinClosureCallReceiverIsNullOrUndefined =
    MoveArgumentsForBuiltinClosure_2<20, Input, Input, *mut u32>;

pub type MoveArgumentsForBuiltinClosureBigIntShiftRightNoThrow =
    MoveArgumentsForBuiltinClosure_2<1043, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureDecrementWithFeedback =
    MoveArgumentsForBuiltinClosure_3<699, Handle<NativeContext>, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureNewSloppyArgumentsElements =
    MoveArgumentsForBuiltinClosure_2<1412, Register, i32, *mut Register>;

pub type MoveArgumentsForBuiltinClosureGrowFastDoubleElements =
    MoveArgumentsForBuiltinClosure_4<136, *mut Register, *mut Register>;

pub type MoveArgumentsForBuiltinClosureBigIntLessThanOrEqual =
    MoveArgumentsForBuiltinClosure_2<1048, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureCreateShallowObjectLiteral = MoveArgumentsForBuiltinClosure<
    1072,
    Handle<NativeContext>,
    Handle<FeedbackVector>,
    TaggedTaggedIndex,
    Handle<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type MoveArgumentsForBuiltinClosureBigIntMultiplyNoThrow =
    MoveArgumentsForBuiltinClosure_2<1029, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureStrictEqualWithEmbeddedFeedback =
    MoveArgumentsForBuiltinClosure<676, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureInstanceOfWithFeedback =
    MoveArgumentsForBuiltinClosure<731, Input, Input, Input, i32, *const Handle<FeedbackVector>>;

pub type MoveArgumentsForBuiltinClosureBigIntModulusNoThrow =
    MoveArgumentsForBuiltinClosure_2<1033, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureGreaterThanOrEqualWithEmbeddedFeedback =
    MoveArgumentsForBuiltinClosure<680, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureForInNext =
    MoveArgumentsForBuiltinClosureInput<1129, i32, Input, Input, Handle<FeedbackVector>>;

pub type MoveArgumentsForBuiltinClosureCallFunctionReceiverIsAny =
    MoveArgumentsForBuiltinClosure_2<17, Input, Input, *mut u32>;

pub type MoveArgumentsForBuiltinClosureNewRestArgumentsElements =
    MoveArgumentsForBuiltinClosure_2<1414, Register, i32, *mut Register>;

pub type MoveArgumentsForBuiltinClosureBigIntUnaryMinus =
    MoveArgumentsForBuiltinClosure_4<1050, Handle<NativeContext>, Input>;

pub type MoveArgumentsForBuiltinClosureCreateShallowArrayLiteral = MoveArgumentsForBuiltinClosure<
    1070,
    Handle<NativeContext>,
    Handle<FeedbackVector>,
    TaggedTaggedIndex,
    Handle<HeapObject>,
    TaggedSmi,
>;

pub type MoveArgumentsForBuiltinClosureSubtractWithFeedback =
    MoveArgumentsForBuiltinClosure<621, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureDefineKeyedOwnIC =
    MoveArgumentsForBuiltinClosureInput<488, Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>;

pub type MoveArgumentsForBuiltinClosureStringAddNoMapCheck =
    MoveArgumentsForBuiltinClosure_2<906, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureConstructWithFeedback =
    MoveArgumentsForBuiltinClosureInput<60, Input, i32, Handle<FeedbackVector>, TransformViewArgsFromToClosure_5>;

pub type MoveArgumentsForBuiltinClosureToName = MoveArgumentsForBuiltinClosure_4<1088, Input, Input>;

pub type MoveArgumentsForBuiltinClosureLoadGlobalICInsideTypeof =
    MoveArgumentsForBuiltinClosure_3<502, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>;

pub type MoveArgumentsForBuiltinClosureBitwiseNotWithFeedback =
    MoveArgumentsForBuiltinClosure_3<698, Handle<NativeContext>, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureCallWithSpread =
    MoveArgumentsForBuiltinClosure<34, Input, Input, i32, Input, transform_view<CallWithSpreadArgsNoSpreadClosure>>;

pub type MoveArgumentsForBuiltinClosureForInPrepare =
    MoveArgumentsForBuiltinClosure_3<734, Input, Input, TaggedTaggedIndex, Handle<FeedbackVector>>;

pub type MoveArgumentsForBuiltinClosureCallApiCallbackOptimizedNoProfiling = MoveArgumentsForBuiltinClosure_3<
    120,
    Handle<NativeContext>,
    *mut ExternalReference,
    i32,
    Handle<FunctionTemplateInfo>,
>;

pub type MoveArgumentsForBuiltinClosureDefineNamedOwnIC =
    MoveArgumentsForBuiltinClosureTaggedIndex<478, Input, Handle<Name>, Input>;

pub type MoveArgumentsForBuiltinClosureStoreInArrayLiteralIC =
    MoveArgumentsForBuiltinClosureTaggedIndex<491, Input, Input, Input>;

pub type MoveArgumentsForBuiltinClosureCreateRegExpLiteral = MoveArgumentsForBuiltinClosure<
    1069,
    Handle<NativeContext>,
    Handle<FeedbackVector>,
    TaggedTaggedIndex,
    Handle<String>,
    TaggedSmi,
>;

pub type MoveArgumentsForBuiltinClosureCallWithArrayLike = MoveArgumentsForBuiltinClosure_2<37, Input, Input, Input>;

pub type MoveArgumentsForBuiltinClosureStoreGlobalIC =
    MoveArgumentsForBuiltinClosure<470, Input, Handle<Name>, Input, TaggedTaggedIndex, Handle<FeedbackVector>>;

pub type MoveArgumentsForBuiltinClosureLessThanOrEqualWithEmbeddedFeedback =
    MoveArgumentsForBuiltinClosure<679, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureToNumeric =
    MoveArgumentsForBuiltinClosure_4<1080, Handle<NativeContext>, *mut Register>;

pub type MoveArgumentsForBuiltinClosureConstructFunctionForwardVarargs =
    MoveArgumentsForBuiltinClosure<58, Input, Input, Input, i32, i32>;

pub type MoveArgumentsForBuiltinClosureCallReceiverIsAny = MoveArgumentsForBuiltinClosure_2<22, Input, Input, *mut u32>;

pub type MoveArgumentsForBuiltinClosureBigIntShiftLeftNoThrow =
    MoveArgumentsForBuiltinClosure_2<1041, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureGetIteratorWithFeedback =
    MoveArgumentsForBuiltinClosure<1131, Input, Input, TaggedTaggedIndex, TaggedTaggedIndex, Handle<FeedbackVector>>;

pub type MoveArgumentsForBuiltinClosureBigIntDivideNoThrow =
    MoveArgumentsForBuiltinClosure_2<1031, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureEqualWithEmbeddedFeedback =
    MoveArgumentsForBuiltinClosure<675, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureNegateWithFeedback =
    MoveArgumentsForBuiltinClosure_3<701, Handle<NativeContext>, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureCreateObjectFromSlowBoilerplate = MoveArgumentsForBuiltinClosure<
    256,
    Handle<NativeContext>,
    Handle<FeedbackVector>,
    TaggedTaggedIndex,
    Handle<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type MoveArgumentsForBuiltinClosureCallFunctionReceiverIsNullOrUndefined =
    MoveArgumentsForBuiltinClosure_2<15, Input, Input, *mut u32>;

pub type MoveArgumentsForBuiltinClosureCheckMaglevType = MoveArgumentsForBuiltinClosure_4<917, Input, TaggedSmi>;

pub type MoveArgumentsForBuiltinClosureBigIntSubtractNoThrow =
    MoveArgumentsForBuiltinClosure_2<1027, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureBigIntAddNoThrow =
    MoveArgumentsForBuiltinClosure_2<1025, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureBitwiseXorWithFeedback =
    MoveArgumentsForBuiltinClosure<628, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureConstructForwardVarargs =
    MoveArgumentsForBuiltinClosure<54, Input, Input, Input, i32, i32>;

pub type MoveArgumentsForBuiltinClosureBigIntLessThan =
    MoveArgumentsForBuiltinClosure_2<1046, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureShiftRightLogicalWithFeedback =
    MoveArgumentsForBuiltinClosure<631, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureCallFunctionReceiverIsNotNullOrUndefined =
    MoveArgumentsForBuiltinClosure_2<16, Input, Input, *mut u32>;

pub type MoveArgumentsForBuiltinClosureToObjectNativeContext =
    MoveArgumentsForBuiltinClosure_4<1089, Handle<NativeContext>, Input>;

pub type MoveArgumentsForBuiltinClosureNewStrictArgumentsElements =
    MoveArgumentsForBuiltinClosure_2<1413, Register, i32, *mut Register>;

pub type MoveArgumentsForBuiltinClosureToStringConvertSymbol = MoveArgumentsForBuiltinClosure_4<1052, Input, Input>;

pub type MoveArgumentsForBuiltinClosureLessThanWithEmbeddedFeedback =
    MoveArgumentsForBuiltinClosure<677, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureAddWithFeedback =
    MoveArgumentsForBuiltinClosure<620, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureShiftLeftWithFeedback =
    MoveArgumentsForBuiltinClosure<629, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureCreateArrayFromSlowBoilerplate = MoveArgumentsForBuiltinClosure<
    255,
    Handle<NativeContext>,
    Handle<FeedbackVector>,
    TaggedTaggedIndex,
    Handle<HeapObject>,
    TaggedSmi,
>;

pub type MoveArgumentsForBuiltinClosureStringFastLocaleCompare =
    MoveArgumentsForBuiltinClosure<1460, Handle<NativeContext>, Input, Input, Input, Input>;

pub type MoveArgumentsForBuiltinClosureCallFunctionForwardVarargs =
    MoveArgumentsForBuiltinClosure_3<40, Input, Input, i32, i32>;

pub type MoveArgumentsForBuiltinClosureBitwiseOrWithFeedback =
    MoveArgumentsForBuiltinClosure<627, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureStringEqualInternalizedString =
    MoveArgumentsForBuiltinClosure_2<74, Input, Handle<InternalizedString>, *mut Register>;

pub type MoveArgumentsForBuiltinClosureBitwiseAndWithFeedback =
    MoveArgumentsForBuiltinClosure<626, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>;

pub type MoveArgumentsForBuiltinClosureDefineNamedOwnInLiteralIC =
    MoveArgumentsForBuiltinClosureTaggedIndex<481, Input, Handle<Name>, Input>;

pub trait Call<T, arg_auto, U, const N: usize>: Sized {
    unsafe fn call(this: *const Self, arg: T, index: integral_constant<usize>);
}

pub trait Call_3<T, arg_auto, U, const N: usize>: Sized {
    unsafe fn call(this: *const Self, arg: T, index: integral_constant<usize>);
}

pub trait Call_6<T>: Sized {
    unsafe fn call(this: *const Self, arg: *const Input, index: integral_constant<usize>);
}

pub trait Call_2<T, const N: usize>: Sized {
    unsafe fn call(this: *const Self, arg: *const Input, index: integral_constant<usize>);
}

pub trait Call_4<T, arg_auto, U, const N: usize>: Sized {
    unsafe fn call(this: *const Self, arg: T, index: integral_constant<usize>);
}

pub trait Call_5<T, const N: usize>: Sized {
    unsafe fn call(this: *const Self, arg: *const Input, index: integral_constant<usize>);
}

impl<const N: i32> Call<i32, *const i32, (), 0>
    for MoveArgumentsForBuiltinClosure_3<
        N,
        Handle<NativeContext>,
        *mut ExternalReference,
        i32,
        Handle<FunctionTemplateInfo>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: i32, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_3::<
            N,
            Handle<NativeContext>,
            *mut ExternalReference,
            i32,
            Handle<FunctionTemplateInfo>,
        >::call::<i32, CallApiCallbackOptimizedDescriptor, 1>(this, arg, index)
    }
}

impl<const N: i32> Call<ExternalReference, *const ExternalReference, (), 0>
    for MoveArgumentsForBuiltinClosure_3<
        N,
        Handle<NativeContext>,
        *mut ExternalReference,
        i32,
        Handle<FunctionTemplateInfo>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: ExternalReference, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_3::<
            N,
            Handle<NativeContext>,
            *mut ExternalReference,
            i32,
            Handle<FunctionTemplateInfo>,
        >::call::<ExternalReference, CallApiCallbackOptimizedDescriptor, 0>(this, arg, index)
    }
}

impl<const N: i32> Call<TaggedTaggedIndex, *const TaggedTaggedIndex, (), 0>
    for MoveArgumentsForBuiltinClosure_3<N, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: TaggedTaggedIndex, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_3::<N, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>::call::<
            TaggedTaggedIndex,
            LoadGlobalWithVectorDescriptor,
            1,
        >(this, arg, index)
    }
}

impl<const N: i32, const M: usize> Call<i32, *const i32, (), M>
    for MoveArgumentsForBuiltinClosure_3<N, Input, Input, i32, i32>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: i32, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_3::<N, Input, Input, i32, i32>::call::<i32, CallForwardVarargsDescriptor, M>(
            this, arg, index,
        )
    }
}

impl<const N: i32> Call<Handle<FunctionTemplateInfo>, *const Handle<FunctionTemplateInfo>, (), 0>
    for MoveArgumentsForBuiltinClosure_3<
        N,
        Handle<NativeContext>,
        *mut ExternalReference,
        i32,
        Handle<FunctionTemplateInfo>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: Handle<FunctionTemplateInfo>, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_3::<
            N,
            Handle<NativeContext>,
            *mut ExternalReference,
            i32,
            Handle<FunctionTemplateInfo>,
        >::call_handle::<FunctionTemplateInfo, CallApiCallbackOptimizedDescriptor, 2>(this, arg, index)
    }
}

impl<T: Copy, const N: i32, const M: usize> Call<Handle<T>, *const Handle<T>, (), M>
    for MoveArgumentsForBuiltinClosure_3<N, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: Handle<T>, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_3::<N, Input, Handle<Name>, TaggedTaggedIndex, Handle<FeedbackVector>>::call_handle::<T, LoadGlobalWithVectorDescriptor, M>(this, arg, index)
    }
}

impl<T: Copy, const BUILTIN: i32, Args0: Copy, Args1: Copy, U: Copy, const N: usize> Call_3<T, *const T, U, N>
    for MoveArgumentsForBuiltinClosure_4<BUILTIN, Args0, Args1>
where
    MaglevAssembler: Move<Register, T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: T, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_4::<BUILTIN, Args0, Args1>::call_2::<T, U, N>(this, arg, index)
    }
}

impl<const BUILTIN: i32, Args0: Copy, Args1: Copy, T: Copy> Call_6<T>
    for MoveArgumentsForBuiltinClosure_4<BUILTIN, Args0, Args1>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_4::<BUILTIN, Args0, Args1>::call::<T>(this, arg, index)
    }
}

impl<const N: i32> Call<i32, *const i32, (), 0>
    for MoveArgumentsForBuiltinClosure_3<N, Handle<NativeContext>, Input, i32, Handle<BytecodeArray>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: i32, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_3::<N, Handle<NativeContext>, Input, i32, Handle<BytecodeArray>>::call_2::<
            i32,
            UnaryOpWithEmbeddedFeedbackDescriptor,
            1,
        >(this, arg, index)
    }
}

impl Call<TaggedTaggedIndex, *const TaggedTaggedIndex, (), 0> for MoveArgumentsForBuiltinClosureForInPrepare {
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: TaggedTaggedIndex, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosureForInPrepare::call_2::<TaggedTaggedIndex, ForInPrepareDescriptor, 1>(
            this, arg, index,
        )
    }
}

impl Call<TaggedSmi, *const TaggedSmi, (), 0> for MoveArgumentsForBuiltinClosureDeleteProperty {
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: TaggedSmi, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosureDeleteProperty::call_2::<TaggedSmi, DeletePropertyDescriptor, 2>(this, arg, index)
    }
}

impl<T: Copy, const BUILTIN: i32, Args0: Copy, Args2: Copy, U: Copy> Call<Handle<T>, *const Handle<T>, U, 0>
    for MoveArgumentsForBuiltinClosure_3<BUILTIN, Args0, Input, Args2, Handle<T>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: Handle<T>, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_3::<BUILTIN, Args0, Input, Args2, Handle<T>>::call_handle_2::<U>(
            this, arg, index,
        )
    }
}

impl<const BUILTIN: i32, Args0: Copy, Args2: Copy, Args3: Copy, T: Copy, const N: usize> Call_2<T, N>
    for MoveArgumentsForBuiltinClosure_3<BUILTIN, Args0, Input, Args2, Args3>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_3::<BUILTIN, Args0, Input, Args2, Args3>::call_input::<T, N>(this, arg, index)
    }
}

impl<const BUILTIN: i32, Args0: Copy, Args1: Copy, Args2: Copy, T: Copy, const N: usize> Call_2<T, N>
    for MoveArgumentsForBuiltinClosure_2<BUILTIN, Args0, Args1, Args2>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_2::<BUILTIN, Args0, Args1, Args2>::call::<T, N>(this, arg, index)
    }
}

impl<const N: i32, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize> Call<i32, *const i32, W, M>
    for MoveArgumentsForBuiltinClosure_2<N, T, U, V>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: i32, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_2::<N, T, U, V>::call_2::<i32, W, M>(this, arg, index)
    }
}

impl<const N: i32, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize> Call<Register, *const Register, W, M>
    for MoveArgumentsForBuiltinClosure_2<N, T, U, V>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: Register, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_2::<N, T, U, V>::call_2::<Register, W, M>(this, arg, index)
    }
}

impl<const N: i32, T: Copy> Call<u32, *const u32, T, 0>
    for MoveArgumentsForBuiltinClosure_2<N, Input, Handle<ScopeInfo>, u32>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: u32, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_2::<N, Input, Handle<ScopeInfo>, u32>::call_2::<u32, T, 1>(this, arg, index)
    }
}

impl Call_3<Register, *const Register, (), 0> for MoveArgumentsForBuiltinClosure_5<135, *mut Register> {
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: Register, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_5::<135, *mut Register>::call_register(this, arg, index)
    }
}

impl<const BUILTIN: i32, const N: usize> Call<Register, *const Register, (), N>
    for MoveArgumentsForBuiltinClosure_4<BUILTIN, *mut Register, *mut Register>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: Register, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_4::<BUILTIN, *mut Register, *mut Register>::call_register::<N>(this, arg, index)
    }
}

impl Call_3<XMMRegister, *const XMMRegister, (), 0> for MoveArgumentsForBuiltinClosure_5<134, *mut XMMRegister> {
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: XMMRegister, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_5::<134, *mut XMMRegister>::call_xmm_register(this, arg, index)
    }
}

impl<const BUILTIN: i32, T: Copy> Call_6<T> for MoveArgumentsForBuiltinClosure_5<BUILTIN, Input> {
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_5::<BUILTIN, Input>::call::<T>(this, arg, index)
    }
}

impl<U: Copy, const BUILTIN: i32, T: Copy, Args2: Copy, V: Copy, const N: usize> Call<Handle<U>, *const Handle<U>, V, N>
    for MoveArgumentsForBuiltinClosure_2<BUILTIN, Input, Handle<T>, Args2>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: Handle<U>, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_2::<BUILTIN, Input, Handle<T>, Args2>::call_handle::<U, V, N>(this, arg, index)
    }
}

impl<T: Copy, const BUILTIN: i32, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy, U: Copy, const N: usize>
    Call_4<T, *const T, U, N> for MoveArgumentsForBuiltinClosure<BUILTIN, Input, Args1, Args2, Args3, Args4>
where
    U: Registers<4>,
    MaglevAssembler: Move<Register, T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: T, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure::<BUILTIN, Input, Args1, Args2, Args3, Args4>::call_2::<T, U, N>(
            this, arg, index,
        )
    }
}

impl<const BUILTIN: i32, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy, T: Copy, const N: usize> Call_5<T, N>
    for MoveArgumentsForBuiltinClosure<BUILTIN, Input, Args1, Args2, Args3, Args4>
where
    T: Registers<4>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure::<BUILTIN, Input, Args1, Args2, Args3, Args4>::call_input_2::<T, N>(
            this, arg, index,
        )
    }
}

impl<const N: usize> Call_4<i32, *const i32, (), N> for MoveArgumentsForBuiltinClosureConstructWithFeedback {
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: i32, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosureConstructWithFeedback::call_i32::<N>(this, arg, index)
    }
}

impl<const N: usize> Call_5<(), N> for MoveArgumentsForBuiltinClosureConstructWithFeedback {
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosureConstructWithFeedback::call_input::<N>(this, arg, index)
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn call_js_builtin(this: *mut Self, builtin: Builtin, parameter_count: u16) {
        // Non-JS builtins must be called via call_builtin().
        // This SBXCHECK is a defense-in-depth measure to ensure that we always
        // generate valid calls here (with matching signatures).
        sbxcheck!(
            Builtins::IsCompatibleJSBuiltin(builtin, parameter_count),
            c"Builtins::IsCompatibleJSBuiltin(builtin, parameter_count)"
        );
        Self::call_builtin_impl(this, builtin);
    }

    #[inline]
    pub unsafe fn call_builtin(this: *mut Self, builtin: Builtin) {
        // JS builtins must be called via call_js_builtin().
        Self::call_builtin_impl(this, builtin);
    }

    #[inline]
    pub unsafe fn call_builtin_impl(this: *mut Self, builtin: Builtin) {
        // Special case allowing calls to DoubleToI, which takes care to preserve all
        // registers and therefore doesn't require special spill handling.
        // Checking that the allow_allocate effect is correct.
        // TODO(dmercadier): also check this on Bazel (currently disabled by the
        // "ifndef GOOGLE3" check), which requires linking the dynamically generated
        // builtins-effects.cc in the final v8 binary.

        // Temporaries have to be reset before calling call_builtin, in case it uses
        // temporaries that alias register parameters.
        rt::object!(reset_temps = TemporaryRegisterScope::construct(this));
        TemporaryRegisterScopeBase::reset_to_default(reset_temps as *mut TemporaryRegisterScopeBase);
        MacroAssembler::call_builtin(this as *mut MacroAssembler, builtin);
    }

    #[inline]
    pub unsafe fn call_builtin_args_input_2(
        this: *mut Self,
        args: *mut Input,
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: *mut Input,
        args_6: *mut TaggedTaggedIndex,
        args_7: *mut Handle<FeedbackVector>,
        args_8: *mut transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
    ) {
        move_arguments_for_builtin_input_construct_with_spread_with_feedback(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        );
        Self::call_builtin(this, 52);
    }

    #[inline]
    pub unsafe fn call_runtime(this: *mut Self, fid: FunctionId) {
        // Temporaries have to be reset before calling CallRuntime, in case it uses
        // temporaries that alias register parameters.
        rt::object!(reset_temps = TemporaryRegisterScope::construct(this));
        TemporaryRegisterScopeBase::reset_to_default(reset_temps as *mut TemporaryRegisterScopeBase);
        MacroAssembler::call_runtime(this as *mut MacroAssembler, fid);
    }

    #[inline]
    pub unsafe fn call_runtime_with_num_args(this: *mut Self, fid: FunctionId, num_args: i32) {
        // Temporaries have to be reset before calling CallRuntime, in case it uses
        // temporaries that alias register parameters.
        rt::object!(reset_temps = TemporaryRegisterScope::construct(this));
        TemporaryRegisterScopeBase::reset_to_default(reset_temps as *mut TemporaryRegisterScopeBase);
        MacroAssembler::call_runtime_with_num_arguments(this as *mut MacroAssembler, fid, num_args);
    }

    #[inline]
    pub unsafe fn set_map_as_root(this: *mut Self, object: Register, map: RootIndex) {
        MacroAssembler::store_tagged_root(
            this as *mut MacroAssembler,
            field_mem_operand(object, offset_of!(HeapObject, map) as i32),
            map,
        );
    }

    #[inline]
    pub unsafe fn smi_tag_int32_and_jump_if_fail_register(
        this: *mut Self,
        dst: Register,
        src: Register,
        fail: *mut Label,
        distance: LabelDistance,
    ) {
        let cond = Self::try_smi_tag_int32(this, dst, src);
        Self::jump_if(this, negate_condition(cond), fail, distance);
    }

    #[inline]
    pub unsafe fn smi_tag_int32_and_jump_if_fail(
        this: *mut Self,
        reg: Register,
        fail: *mut Label,
        distance: LabelDistance,
    ) {
        Self::smi_tag_int32_and_jump_if_fail_register(this, reg, reg, fail, distance);
    }

    #[inline]
    pub unsafe fn smi_tag_int32_and_jump_if_success(
        this: *mut Self,
        dst: Register,
        src: Register,
        success: *mut Label,
        distance: LabelDistance,
    ) {
        let cond = Self::try_smi_tag_int32(this, dst, src);
        Self::jump_if(this, cond, success, distance);
    }

    #[inline]
    pub unsafe fn unchecked_smi_tag_int32_with_src(this: *mut Self, dst: Register, src: Register) {
        Self::try_smi_tag_int32(this, dst, src);
    }

    #[inline]
    pub unsafe fn unchecked_smi_tag_int32(this: *mut Self, reg: Register) {
        Self::unchecked_smi_tag_int32_with_src(this, reg, reg);
    }

    #[inline]
    pub unsafe fn smi_tag_uint32_and_jump_if_fail_register(
        this: *mut Self,
        dst: Register,
        src: Register,
        fail: *mut Label,
        distance: LabelDistance,
    ) {
        // Perform an unsigned comparison against Smi::MAX_VALUE.
        Self::compare_int32_and_jump_if_i32(this, src, Smi::MAX_VALUE, Condition::UnsignedGreaterThan, fail, distance);
        Self::try_smi_tag_int32(this, dst, src);
    }

    #[inline]
    pub unsafe fn smi_tag_uint32_and_jump_if_fail(
        this: *mut Self,
        reg: Register,
        fail: *mut Label,
        distance: LabelDistance,
    ) {
        Self::smi_tag_uint32_and_jump_if_fail_register(this, reg, reg, fail, distance);
    }

    #[inline]
    pub unsafe fn smi_tag_int_ptr_and_jump_if_fail(
        this: *mut Self,
        dst: Register,
        src: Register,
        fail: *mut Label,
        distance: LabelDistance,
    ) {
        Self::check_int_ptr_is_smi(this, src, fail, distance);
        // If the int_ptr is in the Smi range, we can treat it as Int32.
        Self::try_smi_tag_int32(this, dst, src);
    }

    #[inline]
    pub unsafe fn smi_tag_int_ptr_and_jump_if_success(
        this: *mut Self,
        dst: Register,
        src: Register,
        success: *mut Label,
        distance: LabelDistance,
    ) {
        let mut done = Label::new();
        Self::smi_tag_int_ptr_and_jump_if_fail(this, dst, src, &raw mut done, LabelDistance::Far);
        Self::jump(this, success, distance);
        Assembler::bind(this as *mut Assembler, &raw mut done);
    }

    #[inline]
    pub unsafe fn smi_tag_uint32_and_jump_if_success(
        this: *mut Self,
        dst: Register,
        src: Register,
        success: *mut Label,
        distance: LabelDistance,
    ) {
        let mut fail = Label::new();
        Self::smi_tag_uint32_and_jump_if_fail_register(this, dst, src, &raw mut fail, LabelDistance::Near);
        Self::jump(this, success, distance);
        Assembler::bind(this as *mut Assembler, &raw mut fail);
    }

    #[inline]
    pub unsafe fn unchecked_smi_tag_uint32_with_src(this: *mut Self, dst: Register, src: Register) {
        if FlagValues::DEBUG_CODE.to_bool() {
            // Perform an unsigned comparison against Smi::MAX_VALUE.
            Self::compare_int32_and_assert_i32(
                this,
                src,
                Smi::MAX_VALUE,
                Condition::UnsignedLessThanEqual,
                AbortReason::InputDoesNotFitSmi,
            );
        }
        Self::try_smi_tag_int32(this, dst, src);
    }

    #[inline]
    pub unsafe fn unchecked_smi_tag_uint32(this: *mut Self, reg: Register) {
        Self::unchecked_smi_tag_uint32_with_src(this, reg, reg);
    }

    #[inline]
    pub unsafe fn check_int_ptr_is_smi(this: *mut Self, obj: Register, fail: *mut Label, distance: LabelDistance) {
        // TODO(388844115): Optimize this per platform.
        let smi_max_value_int32 = Smi::MAX_VALUE;
        let smi_min_value_int32 = Smi::MIN_VALUE;
        Self::compare_int_ptr_and_jump_if_i32(this, obj, smi_max_value_int32, Condition::GreaterThan, fail, distance);
        Self::compare_int_ptr_and_jump_if_i32(this, obj, smi_min_value_int32, Condition::LessThan, fail, distance);
    }

    #[inline]
    pub unsafe fn smi_add_constant(
        this: *mut Self,
        reg: Register,
        value: i32,
        fail: *mut Label,
        distance: LabelDistance,
    ) {
        Self::smi_add_constant_register(this, reg, reg, value, fail, distance);
    }

    #[inline]
    pub unsafe fn smi_sub_constant(
        this: *mut Self,
        reg: Register,
        value: i32,
        fail: *mut Label,
        distance: LabelDistance,
    ) {
        Self::smi_sub_constant_register(this, reg, reg, value, fail, distance);
    }

    #[inline]
    pub unsafe fn jump_if_string_map(
        this: *mut Self,
        map: Register,
        target: *mut Label,
        distance: LabelDistance,
        jump_if_true: bool,
    ) {
        // All string maps are allocated at the start of the read only heap. Thus,
        // non-strings must have maps with larger (compressed) addresses.
        Self::compare_int32_and_jump_if_i32(
            this,
            map,
            STRING_MAP_UPPER_BOUND as i32,
            if jump_if_true { Condition::UnsignedLessThanEqual } else { Condition::UnsignedGreaterThan },
            target,
            distance,
        );
    }

    #[inline]
    pub unsafe fn jump_if_string(this: *mut Self, heap_object: Register, target: *mut Label, distance: LabelDistance) {
        rt::object!(temps = TemporaryRegisterScope::construct(this));
        let scratch = TemporaryRegisterScope::acquire_scratch(temps);
        MacroAssembler::load_compressed_map(this as *mut MacroAssembler, scratch, heap_object);
        Self::jump_if_string_map(this, scratch, target, distance, true);
    }

    #[inline]
    pub unsafe fn jump_if_not_string(
        this: *mut Self,
        heap_object: Register,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        rt::object!(temps = TemporaryRegisterScope::construct(this));
        let scratch = TemporaryRegisterScope::acquire_scratch(temps);
        MacroAssembler::load_compressed_map(this as *mut MacroAssembler, scratch, heap_object);
        Self::jump_if_string_map(this, scratch, target, distance, false);
    }

    #[inline]
    pub unsafe fn check_js_any_is_string_and_branch(
        this: *mut Self,
        heap_object: Register,
        if_true: *mut Label,
        true_distance: LabelDistance,
        fallthrough_when_true: bool,
        if_false: *mut Label,
        false_distance: LabelDistance,
        fallthrough_when_false: bool,
    ) {
        Self::branch_on_object_type_in_range(
            this,
            heap_object,
            instance_types::FIRST_STRING_TYPE,
            LAST_STRING_TYPE,
            if_true,
            true_distance,
            fallthrough_when_true,
            if_false,
            false_distance,
            fallthrough_when_false,
        );
    }

    #[inline]
    pub unsafe fn string_length(this: *mut Self, result: Register, string: Register) {
        if FlagValues::DEBUG_CODE.to_bool() {
            // Check if {string} is a string.
            Self::assert_object_type_in_range(
                this,
                string,
                instance_types::FIRST_STRING_TYPE,
                LAST_STRING_TYPE,
                AbortReason::UnexpectedValue,
            );
        }
        Self::load_signed_field(
            this,
            result,
            field_mem_operand(string, offset_of!(String, length) as i32),
            size_of::<i32>() as i32,
        );
    }

    #[inline]
    pub unsafe fn load_map_for_compare(this: *mut Self, dst: Register, obj: Register) {
        MacroAssembler::load_compressed_map(this as *mut MacroAssembler, dst, obj);
    }

    #[inline]
    pub unsafe fn define_lazy_deopt_point(this: *mut Self, info: *mut LazyDeoptInfo) {
        LazyDeoptInfo::set_deopting_call_return_pc(
            info,
            AssemblerBase::pc_offset_for_safepoint(this as *const AssemblerBase),
        );
        MaglevCodeGenState::push_lazy_deopt(Self::code_gen_state(this), info);
        {
            rt::temp!(t, MaglevSafepointTableBuilderSafepoint);
            MaglevSafepointTableBuilder::define_safepoint(
                t.p(),
                Self::safepoint_table_builder(this),
                this as *mut Assembler,
            );
            t.live();
        }
        Self::maybe_emit_place_holder_for_deopt(this);
    }

    #[inline]
    pub unsafe fn define_exception_handler_point(this: *mut Self, node: *mut NodeBase) {
        let info = NodeBase::exception_handler_info(node);
        if !ExceptionHandlerInfo::has_exception_handler(info) {
            return;
        }
        ExceptionHandlerInfo::set_pc_offset(info, AssemblerBase::pc_offset_for_safepoint(this as *const AssemblerBase));
        MaglevCodeGenState::push_handler_info(Self::code_gen_state(this), node);
    }

    #[inline]
    pub unsafe fn define_exception_handler_and_lazy_deopt_point(this: *mut Self, node: *mut NodeBase) {
        Self::define_exception_handler_point(this, node);
        Self::define_lazy_deopt_point(this, NodeBase::lazy_deopt_info(node));
    }
}

impl SaveRegisterStateForCall {
    #[inline]
    pub unsafe fn define_safepoint_with_lazy_deopt(this: *mut Self, lazy_deopt_info: *mut LazyDeoptInfo) {
        LazyDeoptInfo::set_deopting_call_return_pc(
            lazy_deopt_info,
            AssemblerBase::pc_offset_for_safepoint((*this).masm as *const AssemblerBase),
        );
        MaglevCodeGenState::push_lazy_deopt(MaglevAssembler::code_gen_state((*this).masm), lazy_deopt_info);
        Self::define_safepoint(this);
        MaglevAssembler::maybe_emit_place_holder_for_deopt((*this).masm);
    }
}

impl MaglevAssembler {
    pub unsafe fn allocate_heap_number(
        this: *mut Self,
        mut register_snapshot: RegisterSnapshot,
        result: Register,
        value: XMMRegister,
    ) {
        // In the case we need to call the runtime, we should spill the value
        // register. Even if it is not live in the next node, otherwise the
        // allocation call might trash it.
        RegListBase::<XMMRegister>::set(&raw mut register_snapshot.live_double_registers, value);
        Self::allocate(
            this,
            register_snapshot,
            result,
            size_of::<HeapNumber>() as i32,
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        Self::set_map_as_root(this, result, RootIndex::HeapNumberMap);
        Self::store_float64(this, field_mem_operand(result, offset_of!(HeapNumber, value) as i32), value);
    }

    pub unsafe fn allocate_two_byte_string(
        this: *mut Self,
        register_snapshot: RegisterSnapshot,
        result: Register,
        length: i32,
    ) {
        let size = SeqTwoByteString::size_for(length);
        Self::allocate(
            this,
            register_snapshot,
            result,
            size,
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        Self::store_tagged_signed_field_smi(this, result, size.wrapping_sub(OBJECT_ALIGNMENT as i32), Smi::zero());
        Self::set_map_as_root(this, result, RootIndex::SeqTwoByteStringMap);
        Self::store_int32_field(this, result, offset_of!(Name, raw_hash_field) as i32, Name::EMPTY_HASH_FIELD);
        Self::store_int32_field(this, result, offset_of!(String, length) as i32, length);
    }

    pub unsafe fn from_any_to_register(this: *mut Self, input: ConstInput, scratch: Register) -> Register {
        if (*input.operand()).is_constant() {
            ValueNode::load_to_register(input.node(), this, scratch);
            return scratch;
        }
        let operand = AllocatedOperand::cast_instruction_operand(input.operand());
        if InstructionOperand::is_register(&raw const operand.base.base) {
            to_register(input.operand())
        } else {
            Self::move_register_operand(this, scratch, Self::to_mem_operand(this, input.operand()));
            scratch
        }
    }

    pub unsafe fn load_single_character_string(this: *mut Self, result: Register, char_code: i32) {
        MacroAssembler::load_root(
            this as *mut MacroAssembler,
            result,
            RootsTable::single_character_string_index(char_code),
        );
    }

    pub unsafe fn load_data_field(
        this: *mut Self,
        access_info: *const PolymorphicAccessInfo,
        result: Register,
        object: Register,
        scratch: Register,
    ) {
        let mut load_source = object;
        // Resolve property holder.
        if PolymorphicAccessInfo::holder(access_info).has_value() {
            load_source = scratch;
            Self::move_register_heap_object(
                this,
                load_source,
                Handle::<HeapObject>::from_handle::<JSObject>(JSObjectRef::object(
                    &PolymorphicAccessInfo::holder(access_info).value(),
                )),
            );
        }
        let field_index = PolymorphicAccessInfo::field_index(access_info);
        if !field_index.is_inobject() {
            let load_source_object = load_source;
            if load_source.base.eq(object.base) {
                load_source = scratch;
            }
            // The field is in the property array, first load it from there.
            Self::load_tagged_field_register(
                this,
                load_source,
                load_source_object,
                offset_of!(JSReceiver, properties_or_hash) as i32,
            );
        }
        Self::load_tagged_field_register(this, result, load_source, field_index.offset());
    }

    pub unsafe fn jump_if_not_undetectable(
        this: *mut Self,
        object: Register,
        scratch: Register,
        check_type: CheckType,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        if matches!(check_type, CheckType::CheckHeapObject) {
            Self::jump_if_smi(this, object, target, distance);
        } else {
            FlagValues::DEBUG_CODE.to_bool();
        }
        // For heap objects, check the map's undetectable bit.
        MacroAssembler::load_map(this as *mut MacroAssembler, scratch, object);
        Self::test_uint8_and_jump_if_all_clear(
            this,
            field_mem_operand(scratch, offset_of!(Map, bit_field) as i32),
            BitFieldBool1U8::MASK_BOOL,
            target,
            distance,
        );
    }

    pub unsafe fn jump_if_undetectable(
        this: *mut Self,
        object: Register,
        scratch: Register,
        check_type: CheckType,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        let mut detectable = Label::new();
        if matches!(check_type, CheckType::CheckHeapObject) {
            Self::jump_if_smi(this, object, &raw mut detectable, LabelDistance::Near);
        } else {
            FlagValues::DEBUG_CODE.to_bool();
        }
        // For heap objects, check the map's undetectable bit.
        MacroAssembler::load_map(this as *mut MacroAssembler, scratch, object);
        Self::test_uint8_and_jump_if_any_set(
            this,
            field_mem_operand(scratch, offset_of!(Map, bit_field) as i32),
            BitFieldBool1U8::MASK_BOOL,
            target,
            distance,
        );
        Assembler::bind(this as *mut Assembler, &raw mut detectable);
    }

    pub unsafe fn jump_if_not_callable(
        this: *mut Self,
        object: Register,
        scratch: Register,
        check_type: CheckType,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        if matches!(check_type, CheckType::CheckHeapObject) {
            Self::jump_if_smi(this, object, target, distance);
        } else {
            FlagValues::DEBUG_CODE.to_bool();
        }
        MacroAssembler::load_map(this as *mut MacroAssembler, scratch, object);
        Self::test_uint8_and_jump_if_all_clear(
            this,
            field_mem_operand(scratch, offset_of!(Map, bit_field) as i32),
            BitFieldBool0U8::MASK_BOOL,
            target,
            distance,
        );
    }

    pub unsafe fn ensure_writable_fast_elements(
        this: *mut Self,
        mut register_snapshot: RegisterSnapshot,
        mut elements: Register,
        mut object: Register,
        scratch: Register,
    ) {
        let mut done = ZoneLabelRef::from_maglev_assembler(this);
        Self::compare_map_with_root(this, elements, RootIndex::FixedArrayMap, scratch);
        Self::jump_to_deferred_if_condition::<
            EnsureWritableFastElementsClosure,
            ZoneLabelRef,
            Register,
            Register,
            *mut RegisterSnapshot,
            Register,
            Register,
            *mut RegisterSnapshot,
            usize,
            u8,
            u8,
            RegisterSnapshot,
        >(
            this,
            Condition::NotEqual,
            &mut EnsureWritableFastElementsClosure { _empty: 0 },
            &raw mut done,
            &raw mut object,
            &raw mut elements,
            &raw mut register_snapshot,
        );
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::deref(&raw mut done));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnsureWritableFastElementsClosure {
    pub _empty: u8,
}

impl EnsureWritableFastElementsClosure {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        done: ZoneLabelRef,
        object: Register,
        result_reg: Register,
        snapshot: RegisterSnapshot,
    ) {
        Self::call(std::ptr::null::<Self>(), masm, done, object, result_reg, snapshot);
    }

    pub unsafe fn __invoke_plain(p0: *mut MaglevAssembler, p1: usize, p2: u8, p3: u8, p4: RegisterSnapshot) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mut done: ZoneLabelRef,
        mut object: Register,
        result_reg: Register,
        mut snapshot: RegisterSnapshot,
    ) {
        {
            RegListBase::<Register>::clear(&raw mut snapshot.live_registers, result_reg);
            RegListBase::<Register>::clear(&raw mut snapshot.live_tagged_registers, result_reg);
            rt::scoped!(SaveRegisterStateForCall, save_register_state = SaveRegisterStateForCall::new(masm, snapshot));
            MaglevAssembler::call_builtin_args_3::<Register, 135, *mut Register, ()>(masm, &raw mut object);
            SaveRegisterStateForCall::define_safepoint(&raw mut save_register_state);
            MaglevAssembler::move_register_register(masm, result_reg, RETURN_REGISTER0);
        }
        MaglevAssembler::jump(masm, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
    }
}

pub trait ToFn<T, U, V, W>: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, T, U, V, W)>;
}

impl ToFn<usize, u8, u8, RegisterSnapshot> for EnsureWritableFastElementsClosure {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)> {
        EnsureWritableFastElementsClosure::to_fn(this)
    }
}

impl MaglevAssembler {
    pub unsafe fn to_boolean(
        this: *mut Self,
        mut value: Register,
        check_type: CheckType,
        mut is_true: ZoneLabelRef,
        mut is_false: ZoneLabelRef,
        fallthrough_when_true: bool,
    ) {
        rt::object!(temps = TemporaryRegisterScope::construct(this));
        if matches!(check_type, CheckType::CheckHeapObject) {
            // Check if {{value}} is Smi. Going through jump_if_smi rather than a
            // CheckSmi condition lets arm64 use tbz instead of tst+b.eq.
            if FlagValues::CODE_COMMENTS.to_bool() {
                AssemblerBase::record_comment(
                    this as *mut AssemblerBase,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"-- Jump to deferred code".as_ptr(),
                        __size: 24,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_67_VALUE.p() }),
                );
            }
            Self::jump_if_smi(
                this,
                value,
                Self::make_deferred_code_move::<
                    MaglevAssemblerToBooleanClosure,
                    Register,
                    ZoneLabelRef,
                    ZoneLabelRef,
                    u8,
                    usize,
                    usize,
                    Register,
                    *mut ZoneLabelRef,
                >(
                    this,
                    &mut MaglevAssemblerToBooleanClosure { _empty: 0 },
                    &raw mut value,
                    &raw mut is_true,
                    &raw mut is_false,
                ),
                LabelDistance::Far,
            );
        } else {
            FlagValues::DEBUG_CODE.to_bool();
        }
        // Check if {{value}} is a falsey root or the true value.
        // Undefined is the first root, so it's the smallest possible pointer
        // value, which means we don't have to subtract it for the range check.
        const {
            assert!(
                crate::static_roots::UndefinedValue as usize + size_of::<Undefined>()
                    == crate::static_roots::NullValue as usize
            )
        };
        const {
            assert!(
                crate::static_roots::FalseValue as usize + size_of::<False>()
                    == crate::static_roots::TrueValue as usize
            )
        };
        Self::compare_int32_and_jump_if_i32(
            this,
            value,
            crate::static_roots::TrueValue as i32,
            Condition::UnsignedLessThan,
            ZoneLabelRef::deref(&raw mut is_false),
            LabelDistance::Far,
        );
        // Reuse the condition flags from the above int32 compare to also check for
        // the true value itself.
        Self::jump_if(this, Condition::Equal, ZoneLabelRef::deref(&raw mut is_true), LabelDistance::Far);
        let mut map = TemporaryRegisterScope::acquire_scratch(temps);
        MacroAssembler::load_map(this as *mut MacroAssembler, map, value);
        if !CompilationDependencies::depend_on_no_undetectable_objects_protector(JSHeapBroker::dependencies(
            MaglevCompilationInfo::broker(Self::compilation_info(this)),
        )) {
            // Check if {{value}} is undetectable.
            Self::test_uint8_and_jump_if_any_set(
                this,
                field_mem_operand(map, offset_of!(Map, bit_field) as i32),
                BitFieldBool1U8::MASK_BOOL,
                ZoneLabelRef::deref(&raw mut is_false),
                LabelDistance::Far,
            );
        }
        // Check if {{value}} is a HeapNumber.
        Self::jump_if_root(
            this,
            map,
            RootIndex::HeapNumberMap,
            Self::make_deferred_code_move::<
                MaglevAssemblerToBooleanClosure_2,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
                u8,
                usize,
                usize,
                Register,
                *mut ZoneLabelRef,
            >(
                this,
                &mut MaglevAssemblerToBooleanClosure_2 { _empty: 0 },
                &raw mut value,
                &raw mut is_true,
                &raw mut is_false,
            ),
            LabelDistance::Far,
        );
        // Check if {{value}} is a BigInt.
        // {{map}} is not needed after this check, we pass to the deferred code, so it
        // can be added to the temporary registers.
        Self::jump_if_root(
            this,
            map,
            RootIndex::BigIntMap,
            Self::make_deferred_code_ref::<
                MaglevAssemblerToBooleanClosure_3,
                Register,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
                u8,
                u8,
                usize,
                usize,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
            >(
                this,
                &mut MaglevAssemblerToBooleanClosure_3 { _empty: 0 },
                &raw mut value,
                &raw mut map,
                &raw mut is_true,
                &raw mut is_false,
            ),
            LabelDistance::Far,
        );
        // Otherwise true.
        if !fallthrough_when_true {
            Self::jump(this, ZoneLabelRef::deref(&raw mut is_true), LabelDistance::Far);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerToBooleanClosure {
    pub _empty: u8,
}

impl MaglevAssemblerToBooleanClosure {
    #[inline]
    pub unsafe fn __invoke(masm: *mut MaglevAssembler, value: Register, is_true: ZoneLabelRef, is_false: ZoneLabelRef) {
        Self::call(std::ptr::null::<Self>(), masm, value, is_true, is_false);
    }

    pub unsafe fn __invoke_plain(p0: *mut MaglevAssembler, p1: u8, p2: usize, p3: usize) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        value: Register,
        mut is_true: ZoneLabelRef,
        mut is_false: ZoneLabelRef,
    ) {
        // Check if {value} is not zero.
        MaglevAssembler::compare_smi_and_jump_if(
            masm,
            value,
            Smi::from_int(0),
            Condition::Equal,
            ZoneLabelRef::deref(&raw mut is_false),
            LabelDistance::Far,
        );
        MaglevAssembler::jump(masm, ZoneLabelRef::deref(&raw mut is_true), LabelDistance::Far);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerToBooleanClosure_2 {
    pub _empty: u8,
}

impl MaglevAssemblerToBooleanClosure_2 {
    #[inline]
    pub unsafe fn __invoke(masm: *mut MaglevAssembler, value: Register, is_true: ZoneLabelRef, is_false: ZoneLabelRef) {
        Self::call(std::ptr::null::<Self>(), masm, value, is_true, is_false);
    }

    pub unsafe fn __invoke_plain(p0: *mut MaglevAssembler, p1: u8, p2: usize, p3: usize) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        value: Register,
        mut is_true: ZoneLabelRef,
        mut is_false: ZoneLabelRef,
    ) {
        MaglevAssembler::compare_double_and_jump_if_zero_or_nan(
            masm,
            field_mem_operand(value, offset_of!(HeapNumber, value) as i32),
            ZoneLabelRef::deref(&raw mut is_false),
            LabelDistance::Far,
        );
        MaglevAssembler::jump(masm, ZoneLabelRef::deref(&raw mut is_true), LabelDistance::Far);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerToBooleanClosure_3 {
    pub _empty: u8,
}

impl MaglevAssemblerToBooleanClosure_3 {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        value: Register,
        map: Register,
        is_true: ZoneLabelRef,
        is_false: ZoneLabelRef,
    ) {
        Self::call(std::ptr::null::<Self>(), masm, value, map, is_true, is_false);
    }

    pub unsafe fn __invoke_plain(p0: *mut MaglevAssembler, p1: u8, p2: u8, p3: usize, p4: usize) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        value: Register,
        map: Register,
        mut is_true: ZoneLabelRef,
        mut is_false: ZoneLabelRef,
    ) {
        rt::object!(temps = TemporaryRegisterScope::construct(masm));
        TemporaryRegisterScope::include_scratch(temps, map);
        MaglevAssembler::test_int32_and_jump_if_all_clear_operand(
            masm,
            field_mem_operand(value, offset_of!(BigInt, base.bitfield) as i32),
            BIT_FIELD_MASK_8 as i32,
            ZoneLabelRef::deref(&raw mut is_false),
            LabelDistance::Far,
        );
        MaglevAssembler::jump(masm, ZoneLabelRef::deref(&raw mut is_true), LabelDistance::Far);
    }
}

pub trait ToFn_2<T, U, V>: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, T, U, V)>;
}

impl ToFn_2<u8, usize, usize> for MaglevAssemblerToBooleanClosure {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)> {
        MaglevAssemblerToBooleanClosure::to_fn(this)
    }
}

impl ToFn_2<u8, usize, usize> for MaglevAssemblerToBooleanClosure_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)> {
        MaglevAssemblerToBooleanClosure_2::to_fn(this)
    }
}

impl ToFn<u8, u8, usize, usize> for MaglevAssemblerToBooleanClosure_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)> {
        MaglevAssemblerToBooleanClosure_3::to_fn(this)
    }
}

impl MaglevAssembler {
    /// Loads {obj} with load_root if it is an immortal immovable root, and returns
    /// whether it did.
    pub unsafe fn try_load_root(this: *mut Self, dst: Register, obj: Handle<HeapObject>) -> bool {
        let mut root_index = RootIndex::UndefinedValue;
        if !RootsTable::is_root_handle(
            Isolate::roots_table(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
            obj,
            &raw mut root_index,
        ) || !RootsTable::is_immortal_immovable(root_index)
        {
            return false;
        }
        MacroAssembler::load_root(this as *mut MacroAssembler, dst, root_index);
        true
    }

    pub unsafe fn materialise_value_node(this: *mut Self, dst: Register, value: *mut ValueNode) {
        match NodeBase::opcode(&raw const (*value).base.base) {
            Opcode::Int32Constant => {
                let int_value = Int32Constant::value(NodeBase::cast::<Int32Constant>(&raw mut (*value).base.base));
                if Smi::is_valid::<i32>(int_value) {
                    Self::move_register_smi(this, dst, Smi::from_int(int_value));
                } else {
                    Self::move_heap_number(this, dst, int_value as f64);
                }
                return;
            }
            Opcode::IntPtrConstant => {
                let intptr_value = IntPtrConstant::value(NodeBase::cast::<IntPtrConstant>(&raw mut (*value).base.base));
                if intptr_value <= i32::MAX as isize && Smi::is_valid::<i32>(intptr_value as i32) {
                    Self::move_register_smi(this, dst, Smi::from_int(intptr_value as i32));
                } else {
                    Self::move_heap_number(this, dst, intptr_value as f64);
                }
                return;
            }
            Opcode::Uint32Constant => {
                let uint_value = Uint32Constant::value(NodeBase::cast::<Uint32Constant>(&raw mut (*value).base.base));
                if Smi::is_valid_u32(uint_value) {
                    Self::move_register_smi(this, dst, Smi::from_int(uint_value as i32));
                } else {
                    Self::move_heap_number(this, dst, uint_value as f64);
                }
                return;
            }
            Opcode::Float64Constant => {
                let double_value = Float64::get_scalar(&Float64Constant::value(NodeBase::cast::<Float64Constant>(
                    &raw mut (*value).base.base,
                )));
                let mut smi_value: i32 = 0;
                if double_to_smi_integer(double_value, &raw mut smi_value) {
                    Self::move_register_smi(this, dst, Smi::from_int(smi_value));
                } else {
                    Self::move_heap_number(this, dst, double_value);
                }
                return;
            }
            Opcode::HoleyFloat64Constant => {
                let float64_value =
                    HoleyFloat64Constant::value(NodeBase::cast::<HoleyFloat64Constant>(&raw mut (*value).base.base));
                if float64_value.is_undefined_or_hole_nan() {
                    MacroAssembler::load_root(this as *mut MacroAssembler, dst, RootIndex::UndefinedValue);
                    return;
                }
                let double_value = Float64::get_scalar(&raw const float64_value);
                let mut smi_value: i32 = 0;
                if double_to_smi_integer(double_value, &raw mut smi_value) {
                    Self::move_register_smi(this, dst, Smi::from_int(smi_value));
                } else {
                    Self::move_heap_number(this, dst, double_value);
                }
                return;
            }
            _ => {}
        }
        let mut builtin_input_value =
            StaticCallInterfaceDescriptor::<NewHeapNumberDescriptor>::get_double_register_parameter(
                NewHeapNumberDescriptorParameterIndices::Value as i32,
            );
        let src = Self::to_mem_operand(this, &RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(value)));
        match NodeBase::properties(&raw const (*value).base.base).value_representation() {
            ValueRepresentation::Int32 => {
                let mut done = Label::new();
                rt::object!(temps = TemporaryRegisterScope::construct(this));
                let scratch = TemporaryRegisterScope::acquire_scratch(temps);
                Self::move_register_operand(this, scratch, src);
                Self::smi_tag_int32_and_jump_if_success(this, dst, scratch, &raw mut done, LabelDistance::Near);
                // If smi tagging fails, instead of bailing out (deopting), we change
                // representation to a HeapNumber.
                Self::int32_to_double(this, builtin_input_value, scratch);
                Self::call_builtin_args_3::<XMMRegister, 134, *mut XMMRegister, ()>(this, &raw mut builtin_input_value);
                Self::move_register_register(this, dst, RETURN_REGISTER0);
                Assembler::bind(this as *mut Assembler, &raw mut done);
            }
            ValueRepresentation::Uint32 => {
                let mut done = Label::new();
                rt::object!(temps = TemporaryRegisterScope::construct(this));
                let scratch = TemporaryRegisterScope::acquire_scratch(temps);
                Self::move_register_operand(this, scratch, src);
                Self::smi_tag_uint32_and_jump_if_success(this, dst, scratch, &raw mut done, LabelDistance::Near);
                // If smi tagging fails, instead of bailing out (deopting), we change
                // representation to a HeapNumber.
                Self::uint32_to_double(this, builtin_input_value, scratch);
                Self::call_builtin_args_3::<XMMRegister, 134, *mut XMMRegister, ()>(this, &raw mut builtin_input_value);
                Self::move_register_register(this, dst, RETURN_REGISTER0);
                Assembler::bind(this as *mut Assembler, &raw mut done);
            }
            ValueRepresentation::Float64 => {
                Self::load_float64(this, builtin_input_value, src);
                Self::call_builtin_args_3::<XMMRegister, 134, *mut XMMRegister, ()>(this, &raw mut builtin_input_value);
                Self::move_register_register(this, dst, RETURN_REGISTER0);
            }
            ValueRepresentation::HoleyFloat64 => {
                let mut load_undefined = Label::new();
                let mut done = Label::new();
                Self::jump_if_hole_nan_operand(this, src, &raw mut load_undefined, LabelDistance::Near);
                Self::jump_if_undefined_nan_operand(this, src, &raw mut load_undefined, LabelDistance::Near);
                Self::load_float64(this, builtin_input_value, src);
                Self::call_builtin_args_3::<XMMRegister, 134, *mut XMMRegister, ()>(this, &raw mut builtin_input_value);
                Self::move_register_register(this, dst, RETURN_REGISTER0);
                Self::jump(this, &raw mut done, LabelDistance::Far);
                Assembler::bind(this as *mut Assembler, &raw mut load_undefined);
                MacroAssembler::load_root(this as *mut MacroAssembler, dst, RootIndex::UndefinedValue);
                Assembler::bind(this as *mut Assembler, &raw mut done);
            }
            ValueRepresentation::IntPtr => {
                let mut done = Label::new();
                rt::object!(temps = TemporaryRegisterScope::construct(this));
                let scratch = TemporaryRegisterScope::acquire_scratch(temps);
                Self::move_register_operand(this, scratch, src);
                Self::smi_tag_int_ptr_and_jump_if_success(this, dst, scratch, &raw mut done, LabelDistance::Near);
                // If smi tagging fails, instead of bailing out (deopting), we change
                // representation to a HeapNumber.
                Self::int_ptr_to_double(this, builtin_input_value, scratch);
                Self::call_builtin_args_3::<XMMRegister, 134, *mut XMMRegister, ()>(this, &raw mut builtin_input_value);
                Self::move_register_register(this, dst, RETURN_REGISTER0);
                Assembler::bind(this as *mut Assembler, &raw mut done);
            }
            ValueRepresentation::Tagged | ValueRepresentation::RawPtr | ValueRepresentation::None => {
                unreachable!();
            }
        }
    }

    pub unsafe fn test_type_of(
        this: *mut Self,
        object: Register,
        literal: LiteralFlag,
        is_true: *mut Label,
        true_distance: LabelDistance,
        fallthrough_when_true: bool,
        is_false: *mut Label,
        false_distance: LabelDistance,
        fallthrough_when_false: bool,
    ) {
        // If both true and false are fallthroughs, we don't have to do anything.
        if fallthrough_when_true && fallthrough_when_false {
            return;
        }
        // IMPORTANT: Note that `object` could be a register that aliases registers in
        // the TemporaryRegisterScope. Make sure that all reads of `object` are before
        // any writes to scratch registers
        match literal {
            LiteralFlag::Number => {
                rt::object!(temps = TemporaryRegisterScope::construct(this));
                let scratch = TemporaryRegisterScope::acquire_scratch(temps);
                Self::jump_if_smi(this, object, is_true, true_distance);
                Self::compare_map_with_root(this, object, RootIndex::HeapNumberMap, scratch);
                Self::branch_label(
                    this,
                    Condition::Equal,
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
            }
            LiteralFlag::String => {
                Self::jump_if_smi(this, object, is_false, false_distance);
                Self::check_js_any_is_string_and_branch(
                    this,
                    object,
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
            }
            LiteralFlag::Symbol => {
                Self::jump_if_smi(this, object, is_false, false_distance);
                Self::branch_on_object_type(
                    this,
                    object,
                    instance_types::SYMBOL_TYPE,
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
            }
            LiteralFlag::Boolean => {
                Self::jump_if_root(this, object, RootIndex::TrueValue, is_true, true_distance);
                MacroAssembler::compare_root_register(
                    this as *mut MacroAssembler,
                    object,
                    RootIndex::FalseValue,
                    ComparisonMode::Default,
                );
                Self::branch_label(
                    this,
                    Condition::Equal,
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
            }
            LiteralFlag::BigInt => {
                Self::jump_if_smi(this, object, is_false, false_distance);
                Self::branch_on_object_type(
                    this,
                    object,
                    instance_types::BIGINT_TYPE,
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
            }
            LiteralFlag::Undefined => {
                rt::object!(temps = TemporaryRegisterScope::construct(this));
                let map = TemporaryRegisterScope::acquire_scratch(temps);
                // Make sure `object` isn't a valid temp here, since we reuse it.
                Self::jump_if_smi(this, object, is_false, false_distance);
                // Check it has the undetectable bit set and it is not null.
                MacroAssembler::load_map(this as *mut MacroAssembler, map, object);
                Self::test_uint8_and_jump_if_all_clear(
                    this,
                    field_mem_operand(map, offset_of!(Map, bit_field) as i32),
                    BitFieldBool1U8::MASK_BOOL,
                    is_false,
                    false_distance,
                );
                MacroAssembler::compare_root_register(
                    this as *mut MacroAssembler,
                    object,
                    RootIndex::NullValue,
                    ComparisonMode::Default,
                );
                Self::branch_label(
                    this,
                    Condition::NotEqual,
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
            }
            LiteralFlag::Function => {
                rt::object!(temps = TemporaryRegisterScope::construct(this));
                let scratch = TemporaryRegisterScope::acquire_scratch(temps);
                Self::jump_if_smi(this, object, is_false, false_distance);
                // Check if callable bit is set and not undetectable.
                MacroAssembler::load_map(this as *mut MacroAssembler, scratch, object);
                Self::branch_label(
                    this,
                    Self::is_callable_and_not_undetectable(this, scratch, scratch),
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
            }
            LiteralFlag::Object => {
                rt::object!(temps = TemporaryRegisterScope::construct(this));
                let scratch = TemporaryRegisterScope::acquire_scratch(temps);
                Self::jump_if_smi(this, object, is_false, false_distance);
                // If the object is null then return true.
                Self::jump_if_root(this, object, RootIndex::NullValue, is_true, true_distance);
                // Check if the object is a receiver type,
                MacroAssembler::load_map(this as *mut MacroAssembler, scratch, object);
                Self::compare_instance_type_and_jump_if(
                    this,
                    scratch,
                    instance_types::FIRST_JS_RECEIVER_TYPE,
                    Condition::LessThan,
                    is_false,
                    false_distance,
                );
                // ... and is not undefined (undetectable) nor callable.
                Self::branch_label(
                    this,
                    Self::is_not_callable_nor_undetactable(this, scratch, scratch),
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
            }
            LiteralFlag::Other => {
                if !fallthrough_when_false {
                    Self::jump(this, is_false, false_distance);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckAndEmitDeferredWriteBarrierClosure<const STORE_MODE: u32> {
    pub _empty: u8,
}

impl<const STORE_MODE: u32> CheckAndEmitDeferredWriteBarrierClosure<STORE_MODE> {
    #[inline]
    pub unsafe fn __invoke<T: Copy>(
        masm: *mut MaglevAssembler,
        done: ZoneLabelRef,
        object: Register,
        offset: T,
        value: Register,
        register_snapshot: RegisterSnapshot,
        value_type: ValueIsCompressed,
    ) where
        Self: Call_7<T>,
    {
        <Self as Call_7<T>>::call(
            std::ptr::null::<Self>(),
            masm,
            done,
            object,
            offset,
            value,
            register_snapshot,
            value_type,
        );
    }
}

impl CheckAndEmitDeferredWriteBarrierClosure<{ MaglevAssemblerStoreMode::Field as u32 }> {
    pub unsafe fn __invoke_plain(
        p0: *mut MaglevAssembler,
        p1: usize,
        p2: u8,
        p3: i32,
        p4: u8,
        p5: RegisterSnapshot,
        p6: u32,
    ) {
        Self::__invoke::<i32>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            p5,
            ValueIsCompressed::value_is_compressed(p6),
        )
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mut done: ZoneLabelRef,
        mut object: Register,
        offset: i32,
        value: Register,
        register_snapshot: RegisterSnapshot,
        value_type: ValueIsCompressed,
    ) {
        if pointer_compression_is_enabled() && matches!(value_type, ValueIsCompressed::ValueIsCompressed) {
            MacroAssembler::decompress_tagged_register(masm as *mut MacroAssembler, value, value);
        }
        {
            // Use the value as the scratch register if possible, since
            // check_page_flag emits slightly better code when value == scratch.
            rt::object!(temp = TemporaryRegisterScope::construct(masm));
            let mut scratch = TemporaryRegisterScope::acquire_scratch(temp);
            if value.base.ne(object.base) && !register_snapshot.live_registers.has(value) {
                scratch = value;
            }
            MacroAssembler::check_page_flag(
                masm as *mut MacroAssembler,
                value,
                scratch,
                MemoryChunk::POINTERS_TO_HERE_ARE_INTERESTING_MASK.to_usize() as i32,
                Condition::Equal,
                ZoneLabelRef::deref(&raw mut done),
                LabelDistance::Far,
            );
        }
        let stub_object_reg = WriteBarrierDescriptor::object_register();
        let slot_reg = WriteBarrierDescriptor::slot_address_register();
        let mut saved = RegListBase::<Register>::new();
        // The record_write stub promises to restore all allocatable registers,
        // but not necessarily non-allocatable registers like temporaries. Make
        // sure we're not trying to keep any non-allocatable registers alive.
        check!(
            register_snapshot.live_registers.sub(ALLOCATABLE_GENERAL_REGISTERS).is_empty(),
            c"(register_snapshot.live_registers - kAllocatableGeneralRegisters) .is_empty()"
        );
        if object.base.ne(stub_object_reg.base) && register_snapshot.live_registers.has(stub_object_reg) {
            RegListBase::<Register>::set(&raw mut saved, stub_object_reg);
        }
        if register_snapshot.live_registers.has(slot_reg) {
            RegListBase::<Register>::set(&raw mut saved, slot_reg);
        }
        MacroAssembler::push_all(masm as *mut MacroAssembler, saved);
        {
            rt::object!(temp = TemporaryRegisterScope::construct(masm));
            if object.base.ne(stub_object_reg.base) {
                // Move the object into the right register before setting the slot
                // address, in case object == slot_reg and overridden by
                // SetSlotAddress.
                MaglevAssembler::move_register_register(masm, stub_object_reg, object);
                object = stub_object_reg;
            }
            MaglevAssembler::set_slot_address_for_tagged_field(masm, slot_reg, object, offset);
        }
        let save_fp_mode: SaveFPRegsMode = if !register_snapshot.live_double_registers.is_empty() {
            SaveFPRegsMode::Save
        } else {
            SaveFPRegsMode::Ignore
        };
        MacroAssembler::call_record_write_stub(
            masm as *mut MacroAssembler,
            object,
            slot_reg,
            save_fp_mode,
            StubCallMode::CallBuiltinPointer,
        );
        MacroAssembler::pop_all(masm as *mut MacroAssembler, saved);
        MaglevAssembler::jump(masm, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
    }
}

impl CheckAndEmitDeferredWriteBarrierClosure<{ MaglevAssemblerStoreMode::FixedArrayElement as u32 }> {
    pub unsafe fn __invoke_plain(
        p0: *mut MaglevAssembler,
        p1: usize,
        p2: u8,
        p3: u8,
        p4: u8,
        p5: RegisterSnapshot,
        p6: u32,
    ) {
        Self::__invoke::<Register>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
            p5,
            ValueIsCompressed::value_is_compressed(p6),
        )
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mut done: ZoneLabelRef,
        mut object: Register,
        mut offset: Register,
        value: Register,
        register_snapshot: RegisterSnapshot,
        value_type: ValueIsCompressed,
    ) {
        if pointer_compression_is_enabled() && matches!(value_type, ValueIsCompressed::ValueIsCompressed) {
            MacroAssembler::decompress_tagged_register(masm as *mut MacroAssembler, value, value);
        }
        {
            // Use the value as the scratch register if possible, since
            // check_page_flag emits slightly better code when value == scratch.
            rt::object!(temp = TemporaryRegisterScope::construct(masm));
            let mut scratch = TemporaryRegisterScope::acquire_scratch(temp);
            if value.base.ne(object.base) && !register_snapshot.live_registers.has(value) {
                scratch = value;
            }
            MacroAssembler::check_page_flag(
                masm as *mut MacroAssembler,
                value,
                scratch,
                MemoryChunk::POINTERS_TO_HERE_ARE_INTERESTING_MASK.to_usize() as i32,
                Condition::Equal,
                ZoneLabelRef::deref(&raw mut done),
                LabelDistance::Far,
            );
        }
        let stub_object_reg = WriteBarrierDescriptor::object_register();
        let slot_reg = WriteBarrierDescriptor::slot_address_register();
        let mut saved = RegListBase::<Register>::new();
        // The record_write stub promises to restore all allocatable registers,
        // but not necessarily non-allocatable registers like temporaries. Make
        // sure we're not trying to keep any non-allocatable registers alive.
        check!(
            register_snapshot.live_registers.sub(ALLOCATABLE_GENERAL_REGISTERS).is_empty(),
            c"(register_snapshot.live_registers - kAllocatableGeneralRegisters) .is_empty()"
        );
        if object.base.ne(stub_object_reg.base) && register_snapshot.live_registers.has(stub_object_reg) {
            RegListBase::<Register>::set(&raw mut saved, stub_object_reg);
        }
        if register_snapshot.live_registers.has(slot_reg) {
            RegListBase::<Register>::set(&raw mut saved, slot_reg);
        }
        MacroAssembler::push_all(masm as *mut MacroAssembler, saved);
        {
            rt::object!(temp = TemporaryRegisterScope::construct(masm));
            if offset.base.eq(stub_object_reg.base) || offset.base.eq(slot_reg.base) {
                // Move the offset into a scratch register before setting up
                // stub_object_reg or slot_reg, in case it aliases one of them and
                // is clobbered by the write to them.
                // TODO(leszeks): We could instead be smarter in
                // set_slot_address_for_fixed_array_element and allow the slot_reg to
                // alias either object or offset.
                let mut scratch = TemporaryRegisterScope::acquire_scratch(temp);
                MaglevAssembler::move_register_register(masm, scratch, offset);
                offset = scratch;
            }
            if object.base.ne(stub_object_reg.base) {
                // Move the object into the right register before setting the slot
                // address, in case object == slot_reg and overridden by
                // SetSlotAddress.
                MaglevAssembler::move_register_register(masm, stub_object_reg, object);
                object = stub_object_reg;
            }
            check!(!are_aliased(slot_reg, object, offset), c"!AreAliased(slot_reg, object, offset)");
            MaglevAssembler::set_slot_address_for_fixed_array_element(masm, slot_reg, object, offset);
        }
        let save_fp_mode: SaveFPRegsMode = if !register_snapshot.live_double_registers.is_empty() {
            SaveFPRegsMode::Save
        } else {
            SaveFPRegsMode::Ignore
        };
        MacroAssembler::call_record_write_stub(
            masm as *mut MacroAssembler,
            object,
            slot_reg,
            save_fp_mode,
            StubCallMode::CallBuiltinPointer,
        );
        MacroAssembler::pop_all(masm as *mut MacroAssembler, saved);
        MaglevAssembler::jump(masm, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
    }
}

pub trait ToFn_3<T, U, V, W, X>: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, T, U, V, u8, W, X)>;
}

pub trait Call_7<T>: Sized {
    unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        done: ZoneLabelRef,
        object: Register,
        offset: T,
        value: Register,
        register_snapshot: RegisterSnapshot,
        value_type: ValueIsCompressed,
    );
}

impl ToFn_3<usize, u8, i32, RegisterSnapshot, u32>
    for CheckAndEmitDeferredWriteBarrierClosure<{ MaglevAssemblerStoreMode::Field as u32 }>
{
    #[inline(always)]
    unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)> {
        CheckAndEmitDeferredWriteBarrierClosure::<{ MaglevAssemblerStoreMode::Field as u32 }>::to_fn(this)
    }
}

impl Call_7<i32> for CheckAndEmitDeferredWriteBarrierClosure<{ MaglevAssemblerStoreMode::Field as u32 }> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        done: ZoneLabelRef,
        object: Register,
        offset: i32,
        value: Register,
        register_snapshot: RegisterSnapshot,
        value_type: ValueIsCompressed,
    ) {
        CheckAndEmitDeferredWriteBarrierClosure::<{ MaglevAssemblerStoreMode::Field as u32 }>::call(
            this,
            masm,
            done,
            object,
            offset,
            value,
            register_snapshot,
            value_type,
        )
    }
}

impl ToFn_3<usize, u8, u8, RegisterSnapshot, u32>
    for CheckAndEmitDeferredWriteBarrierClosure<{ MaglevAssemblerStoreMode::FixedArrayElement as u32 }>
{
    #[inline(always)]
    unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)> {
        CheckAndEmitDeferredWriteBarrierClosure::<{ MaglevAssemblerStoreMode::FixedArrayElement as u32 }>::to_fn(this)
    }
}

impl Call_7<Register>
    for CheckAndEmitDeferredWriteBarrierClosure<{ MaglevAssemblerStoreMode::FixedArrayElement as u32 }>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        done: ZoneLabelRef,
        object: Register,
        offset: Register,
        value: Register,
        register_snapshot: RegisterSnapshot,
        value_type: ValueIsCompressed,
    ) {
        CheckAndEmitDeferredWriteBarrierClosure::<{ MaglevAssemblerStoreMode::FixedArrayElement as u32 }>::call(
            this,
            masm,
            done,
            object,
            offset,
            value,
            register_snapshot,
            value_type,
        )
    }
}

impl MaglevAssembler {
    pub unsafe fn check_and_emit_deferred_trusted_pointer_write_barrier(
        this: *mut Self,
        mut object: Register,
        mut offset: i32,
        mut value: Register,
        mut register_snapshot: RegisterSnapshot,
        mut tag: TrustedPointerTag,
    ) {
        let mut done = ZoneLabelRef::from_maglev_assembler(this);
        let deferred_write_barrier = Self::make_deferred_code_register_ref::<
            CheckAndEmitDeferredTrustedPointerWriteBarrierClosure,
            ZoneLabelRef,
            Register,
            i32,
            RegisterSnapshot,
            TrustedPointerTag,
            usize,
            u8,
            i32,
            RegisterSnapshot,
            TrustedPointerTag,
        >(
            this,
            &mut CheckAndEmitDeferredTrustedPointerWriteBarrierClosure { _empty: 0 },
            &raw mut done,
            &raw mut object,
            &raw mut offset,
            &raw mut value,
            &raw mut register_snapshot,
            &raw mut tag,
        );
        MacroAssembler::jump_if_marking(this as *mut MacroAssembler, deferred_write_barrier, LabelDistance::Far);
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::deref(&raw mut done));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckAndEmitDeferredTrustedPointerWriteBarrierClosure {
    pub _empty: u8,
}

impl CheckAndEmitDeferredTrustedPointerWriteBarrierClosure {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        done: ZoneLabelRef,
        object: Register,
        offset: i32,
        value: Register,
        register_snapshot: RegisterSnapshot,
        tag: TrustedPointerTag,
    ) {
        Self::call(std::ptr::null::<Self>(), masm, done, object, offset, value, register_snapshot, tag);
    }

    pub unsafe fn __invoke_plain(
        p0: *mut MaglevAssembler,
        p1: usize,
        p2: u8,
        p3: i32,
        p4: u8,
        p5: RegisterSnapshot,
        p6: TrustedPointerTag,
    ) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, rt::same_bytes(p4), p5, p6)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mut done: ZoneLabelRef,
        mut object: Register,
        offset: i32,
        value: Register,
        register_snapshot: RegisterSnapshot,
        tag: TrustedPointerTag,
    ) {
        let stub_object_reg = TrustedPointerWriteBarrierDescriptor::object_register();
        let slot_reg = TrustedPointerWriteBarrierDescriptor::slot_address_register();
        let tag_reg = TrustedPointerWriteBarrierDescriptor::trusted_pointer_tag_register();
        let mut saved = RegListBase::<Register>::new();
        if object.base.ne(stub_object_reg.base) && register_snapshot.live_registers.has(stub_object_reg) {
            RegListBase::<Register>::set(&raw mut saved, stub_object_reg);
        }
        if register_snapshot.live_registers.has(slot_reg) {
            RegListBase::<Register>::set(&raw mut saved, slot_reg);
        }
        if register_snapshot.live_registers.has(tag_reg) {
            RegListBase::<Register>::set(&raw mut saved, tag_reg);
        }
        MacroAssembler::push_all(masm as *mut MacroAssembler, saved);
        if object.base.ne(stub_object_reg.base) {
            MaglevAssembler::move_register_register(masm, stub_object_reg, object);
            object = stub_object_reg;
        }
        MaglevAssembler::set_slot_address_for_tagged_field(masm, slot_reg, object, offset);
        MaglevAssembler::move_register_trusted_pointer_tag(masm, tag_reg, tag);
        let save_fp_mode: SaveFPRegsMode = if !register_snapshot.live_double_registers.is_empty() {
            SaveFPRegsMode::Save
        } else {
            SaveFPRegsMode::Ignore
        };
        MaglevAssembler::call_builtin(masm, Builtins::TrustedPointerBarrier(save_fp_mode));
        MacroAssembler::pop_all(masm as *mut MacroAssembler, saved);
        MaglevAssembler::jump(masm, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
    }
}

impl ToFn_3<usize, u8, i32, RegisterSnapshot, TrustedPointerTag>
    for CheckAndEmitDeferredTrustedPointerWriteBarrierClosure
{
    #[inline(always)]
    unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)> {
        CheckAndEmitDeferredTrustedPointerWriteBarrierClosure::to_fn(this)
    }
}

impl MaglevAssembler {
    /// Preserves all registers that are in the register snapshot, but is otherwise
    /// allowed to clobber both input registers if they are not in the snapshot.
    ///
    /// For maximum efficiency, prefer:
    ///   * Having `object` == WriteBarrierDescriptor::object_register(),
    ///   * Not having WriteBarrierDescriptor::slot_address_register() in the
    ///     register snapshot,
    ///   * Not having `value` in the register snapshot, allowing it to be
    ///     clobbered.
    pub unsafe fn store_tagged_field_with_write_barrier(
        this: *mut Self,
        object: Register,
        offset: i32,
        value: Register,
        register_snapshot: RegisterSnapshot,
        value_is_compressed: ValueIsCompressed,
        value_can_be_smi: ValueCanBeSmi,
    ) {
        Self::store_tagged_field_no_write_barrier(this, object, offset, value);
        Self::check_and_emit_deferred_write_barrier::<i32, { MaglevAssemblerStoreMode::Field as u32 }, i32>(
            this,
            object,
            offset,
            value,
            register_snapshot,
            value_is_compressed,
            value_can_be_smi,
        );
    }

    pub unsafe fn store_trusted_pointer_field_with_write_barrier(
        this: *mut Self,
        object: Register,
        offset: i32,
        value: Register,
        register_snapshot: RegisterSnapshot,
        tag: TrustedPointerTag,
    ) {
        Self::store_trusted_pointer_field_no_write_barrier(this, object, offset, value);
        Self::check_and_emit_deferred_trusted_pointer_write_barrier(
            this,
            object,
            offset,
            value,
            register_snapshot,
            tag,
        );
    }

    /// The registers WriteBarrierDescriptor::object_register and
    /// WriteBarrierDescriptor::slot_address_register can be clobbered.
    pub unsafe fn store_fixed_array_element_with_write_barrier(
        this: *mut Self,
        array: Register,
        index: Register,
        value: Register,
        register_snapshot: RegisterSnapshot,
    ) {
        if FlagValues::DEBUG_CODE.to_bool() {
            let mut ok = Label::new();
            // Allow WeakHomomorphicFixedArray down this FixedArray path since it has
            // the same data start offset.
            Self::jump_if_object_type(
                this,
                array,
                instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE,
                &raw mut ok,
                LabelDistance::Near,
            );
            Self::assert_object_type(
                this,
                array,
                instance_types::FIXED_ARRAY_TYPE,
                AbortReason::UnexpectedInstanceType,
            );
            Assembler::bind(this as *mut Assembler, &raw mut ok);
            Self::compare_int32_and_assert_i32(
                this,
                index,
                0,
                Condition::GreaterThanEqual,
                AbortReason::UnexpectedNegativeValue,
            );
        }
        Self::store_fixed_array_element_no_write_barrier(this, array, index, value);
        Self::check_and_emit_deferred_write_barrier::<
            Register,
            { MaglevAssemblerStoreMode::FixedArrayElement as u32 },
            u8,
        >(
            this,
            array,
            index,
            value,
            register_snapshot,
            ValueIsCompressed::ValueIsDecompressed,
            ValueCanBeSmi::ValueCanBeSmi,
        );
    }

    pub unsafe fn try_migrate_instance(
        this: *mut Self,
        object: Register,
        register_snapshot: *mut RegisterSnapshot,
        fail: *mut Label,
    ) {
        let mut return_val: Register;
        {
            rt::scoped!(
                SaveRegisterStateForCall,
                save_register_state = SaveRegisterStateForCall::new(this, *register_snapshot)
            );
            Self::push::<Register>(this, object);
            Self::move_register_heap_object(
                this,
                CONTEXT_REGISTER,
                Handle::<HeapObject>::from_handle::<NativeContext>(NativeContextRef::object(&Self::native_context(
                    this,
                ))),
            );
            Self::call_runtime(this, FunctionId::TryMigrateInstance);
            SaveRegisterStateForCall::define_safepoint(&raw mut save_register_state);
            // Make sure the return value is preserved across the live register
            // restoring pop all.
            return_val = RETURN_REGISTER0;
            rt::object!(temps = TemporaryRegisterScope::construct(this));
            let scratch = TemporaryRegisterScope::acquire_scratch(temps);
            if (*register_snapshot).live_registers.has(return_val) {
                Self::move_register_register(this, scratch, return_val);
                return_val = scratch;
            }
        }
        // On failure, the returned value is Smi zero.
        Self::compare_tagged_and_jump_if(this, return_val, Smi::zero(), Condition::Equal, fail, LabelDistance::Far);
    }

    pub unsafe fn try_migrate_instance_and_mark_map_as_migration_target(
        this: *mut Self,
        object: Register,
        register_snapshot: *mut RegisterSnapshot,
    ) {
        rt::scoped!(
            SaveRegisterStateForCall,
            save_register_state = SaveRegisterStateForCall::new(this, *register_snapshot)
        );
        Self::push::<Register>(this, object);
        Self::move_register_heap_object(
            this,
            CONTEXT_REGISTER,
            Handle::<HeapObject>::from_handle::<NativeContext>(NativeContextRef::object(&Self::native_context(this))),
        );
        Self::call_runtime(this, FunctionId::TryMigrateInstanceAndMarkMapAsMigrationTarget);
        SaveRegisterStateForCall::define_safepoint(&raw mut save_register_state);
    }

    pub unsafe fn reset_last_young_allocation(this: *mut Self) {
        let last_young_allocation_address =
            ExternalReference::last_young_allocation_address((*(this as *mut MacroAssemblerBase)).isolate);
        Self::move_external_reference(this, last_young_allocation_address, 0);
    }
}

pub unsafe fn attempt_on_stack_replacement(
    masm: *mut MaglevAssembler,
    mut no_code_for_osr: ZoneLabelRef,
    node: *mut ReduceInterruptBudgetForLoop,
    scratch0: Register,
    scratch1: Register,
    feedback_slot: FeedbackSlot,
) {
    // 1) Presence of cached OSR Turbofan code.
    // 2) The OSR urgency exceeds the current loop depth - in that case, call
    //    into runtime to trigger a Turbofan OSR compilation. A non-zero return
    //    value means we should deopt into Ignition which will handle all further
    //    necessary steps (rewriting the stack frame, jumping to OSR'd code).
    //
    // See also: InterpreterAssembler::on_stack_replacement.

    // Case 1).
    let mut deopt = Label::new();
    MacroAssembler::try_load_optimized_osr_code(
        masm as *mut MacroAssembler,
        scratch1,
        CodeKind::TURBOFAN_JS,
        scratch0,
        feedback_slot,
        &raw mut deopt,
        LabelDistance::Far,
    );
    // Case 2).
    MaglevAssembler::load_byte(
        masm,
        scratch1,
        field_mem_operand(scratch0, offset_of!(FeedbackVector, osr_state) as i32),
    );
    MacroAssembler::decode_field::<{ DECODE_FIELD_SHIFT_U32_BIT_FIELD }, { DECODE_FIELD_MASK_U32_BIT_FIELD }>(
        masm as *mut MacroAssembler,
        scratch1,
    );
    MaglevAssembler::jump_if_byte(
        masm,
        Condition::UnsignedLessThanEqual,
        scratch1,
        ReduceInterruptBudgetForLoop::loop_depth(node),
        ZoneLabelRef::deref(&raw mut no_code_for_osr),
        LabelDistance::Far,
    );
    // If tiering is already in progress wait.
    const { assert!(BitFieldBool1U16::MASK_BOOL as i32 <= 0xff) };
    MaglevAssembler::test_uint8_and_jump_if_any_set(
        masm,
        field_mem_operand(scratch0, offset_of!(FeedbackVector, flags) as i32),
        BitFieldBool1U16::MASK_BOOL as u8,
        ZoneLabelRef::deref(&raw mut no_code_for_osr),
        LabelDistance::Far,
    );
    {
        // The osr_urgency exceeds the current loop_depth, signaling an OSR
        // request. Call into runtime to compile.
        let snapshot = *NodeBase::register_snapshot(&raw const (*node).base.base.base.base.base);
        rt::scoped!(SaveRegisterStateForCall, save_register_state = SaveRegisterStateForCall::new(masm, snapshot));
        MaglevAssembler::push::<TaggedSmi>(
            masm,
            Smi::from_int(ReduceInterruptBudgetForLoop::osr_offset(node).to_int()),
        );
        MaglevAssembler::move_register_heap_object(
            masm,
            CONTEXT_REGISTER,
            Handle::<HeapObject>::from_handle::<NativeContext>(NativeContextRef::object(
                &MaglevAssembler::native_context(masm),
            )),
        );
        MaglevAssembler::call_runtime_with_num_args(masm, FunctionId::CompileOptimizedOSRFromMaglev, 1);
        SaveRegisterStateForCall::define_safepoint(&raw mut save_register_state);
        MaglevAssembler::move_register_register(masm, scratch1, RETURN_REGISTER0);
    }
    // A `0` return value means there is no OSR code available yet. Continue
    // execution in Maglev, OSR code will be picked up once it exists and is
    // cached on the feedback vector.
    MaglevAssembler::compare_tagged_and_jump_if(
        masm,
        scratch1,
        Smi::zero(),
        Condition::Equal,
        ZoneLabelRef::deref(&raw mut no_code_for_osr),
        LabelDistance::Far,
    );
    Assembler::bind(masm as *mut Assembler, &raw mut deopt);
    if (*V8_FLAGS.p()).turbofan.to_bool() {
        // None of the mutated input registers should be a register input into the
        // eager deopt info.
        MaglevAssembler::emit_eager_deopt::<ReduceInterruptBudgetForLoop>(
            masm,
            node,
            DeoptimizeReason::PrepareForOnStackReplacement,
        );
    } else {
        // Continue execution in Maglev. With TF disabled we cannot OSR and thus it
        // doesn't make sense to start the process. We do still perform all
        // remaining bookkeeping above though, to keep Maglev code behavior roughly
        // the same in both configurations.
        MaglevAssembler::jump(masm, ZoneLabelRef::deref(&raw mut no_code_for_osr), LabelDistance::Far);
    }
}

pub unsafe fn attempt_on_stack_replacement_plain(
    p0: *mut MaglevAssembler,
    p1: usize,
    p2: *mut ReduceInterruptBudgetForLoop,
    p3: u8,
    p4: u8,
    p5: u32,
) {
    attempt_on_stack_replacement(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3), rt::same_bytes(p4), rt::same_bytes(p5))
}

impl MaglevAssembler {
    pub unsafe fn try_on_stack_replacement(
        this: *mut Self,
        mut node: *mut ReduceInterruptBudgetForLoop,
        mut feedback_slot: FeedbackSlot,
    ) {
        rt::object!(temps = TemporaryRegisterScope::construct(this));
        let mut scratch0 = TemporaryRegisterScopeBase::acquire(temps as *mut TemporaryRegisterScopeBase);
        let mut scratch1 = TemporaryRegisterScopeBase::acquire(temps as *mut TemporaryRegisterScopeBase);
        let osr_state = scratch1;
        Self::move_register_heap_object(
            this,
            scratch0,
            Handle::<HeapObject>::from_handle::<FeedbackVector>(FeedbackVectorRef::object(
                &MaglevCompilationUnit::feedback(MaglevCompilationInfo::toplevel_compilation_unit(
                    Self::compilation_info(this),
                )),
            )),
        );
        Self::load_byte(this, osr_state, field_mem_operand(scratch0, offset_of!(FeedbackVector, osr_state) as i32));
        let mut no_code_for_osr = ZoneLabelRef::from_maglev_assembler(this);
        if (*V8_FLAGS.p()).maglev_osr.to_bool() {
            // In case we use maglev_osr, we need to explicitly know if there is
            // turbofan code waiting for us (i.e., ignore the
            // MaybeHasMaglevOsrCodeBit).
            MacroAssembler::decode_field::<
                { DECODE_FIELD_SHIFT_U32_BIT_FIELD_BIT_FIELD_UNION },
                { DECODE_FIELD_MASK_U32_BIT_FIELD_BIT_FIELD_UNION },
            >(this as *mut MacroAssembler, osr_state);
        }
        // The quick initial OSR check. If it passes, we proceed on to more
        // expensive OSR logic.
        Self::compare_int32_and_jump_if_i32(
            this,
            osr_state,
            ReduceInterruptBudgetForLoop::loop_depth(node),
            Condition::UnsignedGreaterThan,
            Self::make_deferred_code_ref_fn::<
                usize,
                *mut ReduceInterruptBudgetForLoop,
                u8,
                u8,
                u32,
                ZoneLabelRef,
                *mut ReduceInterruptBudgetForLoop,
                Register,
                Register,
                FeedbackSlot,
                *mut Register,
            >(
                this,
                Some(attempt_on_stack_replacement_plain),
                &raw mut no_code_for_osr,
                &raw mut node,
                &raw mut scratch0,
                &raw mut scratch1,
                &raw mut feedback_slot,
            ),
            LabelDistance::Far,
        );
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::deref(&raw mut no_code_for_osr));
    }
}
