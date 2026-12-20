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
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::ranges::transform_view;
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_183_VALUE, SOURCE_LOCATION_IMPL_607_VALUE, SOURCE_LOCATION_IMPL_66_VALUE, source_location,
    source_location_impl,
};
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleBuiltinStringPrototypeCharCodeOrCodePointAtModeRegisterSnapshot, TupleFeedbackVectorFeedbackVector,
    TupleHandle, TupleI32IotaView, TupleInputFeedbackVectorHandleI32, TupleInputMoveI32IotaView,
    TupleInputMoveI32MoveFeedbackVector, TupleInputMoveInputInput, TupleInputTaggedIndexTaggedI32,
    TupleMaglevAssemblerI32RegisterSnapshot, TupleMaglevAssemblerRegisterFeedbackSlot,
    TupleMaglevAssemblerRegisterMaybeGrowFastElements, TupleMaglevAssemblerRegisterMigrateMapIfNeeded,
    TupleMaglevAssemblerRegisterRegister, TupleMaglevAssemblerRegisterRegisterSnapshot,
    TupleMaglevAssemblerRegisterRegisterSnapshot_2, TupleMaglevAssemblerRegisterRegisterSnapshot_3,
    TupleMaglevAssemblerRegisterRegister_3, TupleMaglevAssemblerRegisterRegister_4,
    TupleMaglevAssemblerRegisterSnapshotRegister, TupleMaglevAssemblerRegisterZoneLabelRef,
    TupleMaglevAssemblerToNumberOrNumeric, TupleMaglevAssemblerZoneLabelRefRegister, TupleObjectConversionRegister,
    TupleRegisterMapRef, TupleRegisterRegister, TupleRegisterRegisterSnapshot, TupleRegisterSnapshotMigrateMapIfNeeded,
    TupleRegisterSnapshotRegisterRegister, TupleRegisterSnapshotRegisterZoneLabelRef,
    TupleRegisterSnapshotZoneLabelRefI32, TupleRegisterSnapshotZoneLabelRefRegister, TupleRegisterZoneLabelRef,
    TupleZoneLabelRefFeedbackSlot, TupleZoneLabelRefMaybeGrowFastElements, TupleZoneLabelRefRegister,
    TupleZoneLabelRefRegisterSnapshotI32, TupleZoneLabelRefRegisterSnapshotI32_2,
    TupleZoneLabelRefRegisterSnapshotRegister, apply_2, apply_3, apply_6, apply_fn_ref, apply_fn_ref_2, apply_move_8,
    apply_tuple, apply_tuple_2, get_mut_0_4, get_mut_0_5, get_mut_0_8, get_mut_0_tuple_3, make_tuple_13, tuple,
    tuple_1_2, tuple_2, tuple_4, tuple_5, tuple_6, tuple_7, tuple_cat_maglev_assembler_register,
    tuple_cat_maglev_assembler_tuple, tuple_cat_maglev_assembler_tuple_2, tuple_cat_tuple, tuple_cat_tuple_tuple,
    tuple_cat_tuple_tuple_2, tuple_cat_tuple_tuple_3,
};
use crate::lib::type_traits::{CallWithAlt, integral_constant};
use crate::lib::utility::{__integer_sequence_0, __integer_sequence_2};
use crate::lib::variant::{UnionZone, __traits_2, variant_2};
use crate::lib::vector::vector;
use crate::src::base::template_utils;
use crate::src::base::bit_field::{BIT_FIELD_MASK_8, BitField};
use crate::src::base::iterator::{Dec, iterator_range, make_iterator_range};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::base::template_utils::{
    Call, CallInput, CallInput_2, CallInput_3, CallRegister, CallTaggedIndex, GetOperation, NewWithU,
    TupleForEachWithIndexImpl, TupleForEachWithIndexImpl_2, TupleSliceImpl, TupleSliceImplNativeContext_2, tuple_drop,
    tuple_drop_0, tuple_drop_0_2, tuple_drop_1_input, tuple_drop_1_input_2, tuple_drop_1_move, tuple_drop_1_move_2,
    tuple_drop_1_move_3, tuple_drop_1_tuple, tuple_drop_5, tuple_for_each_with_index, tuple_for_each_with_index_input,
    tuple_for_each_with_index_input_2, tuple_for_each_with_index_tuple_ref, tuple_for_each_with_index_tuple_ref_2,
    tuple_for_each_with_index_tuple_ref_3, tuple_for_each_with_index_tuple_ref_4, tuple_head, tuple_head_1,
    tuple_head_2, tuple_head_3, tuple_head_4, tuple_head_5,
};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::assembler::{AssemblerBase, AssemblerBuffer};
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
    DECODE_FIELD_MASK_U32, DECODE_FIELD_MASK_U32_BIT_FIELD_UNION, DECODE_FIELD_SHIFT_U32,
    DECODE_FIELD_SHIFT_U32_BIT_FIELD_UNION, MacroAssembler, field_mem_operand,
};
use crate::src::codegen::x64::register_x64::{CONTEXT_REGISTER, RETURN_REGISTER0, Register, XMMRegister};
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, DOUBLE_SIZE, OBJECT_ALIGNMENT, SYSTEM_POINTER_SIZE, SaveFPRegsMode,
    StubCallMode,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::heap_refs::{FeedbackVectorRef, JSObjectRef, MapRef, NativeContextRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::operations::Get;
use crate::src::copies::base::template_utils::{tuple_drop_i32, tuple_drop_input_move, tuple_drop_input_tuple};
use crate::src::copies::lib::tuple::{
    TupleInput, TupleInputInput, TupleRegister, TupleXMMRegister, TupleZoneLabelRef, apply_fn, apply_fn_2, apply_fn_3,
    tuple_cat, tuple_cat_2, tuple_cat_3,
};
use crate::src::copies::lib::utility::{__integer_sequence_3, __integer_sequence_4};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::gen_::intl_wasm::interface_descriptors::{DetachContextCellDescriptor, ForInNextDescriptor};
use crate::src::handles::handles::Handle;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_gen_state::{DeferredCodeInfo, MaglevCodeGenState, to_register};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_ir::{
    ArgsFromToClosure, AssertCondition, BuiltinStringPrototypeCharCodeOrCodePointAtMode,
    CallWithSpreadArgsNoSpreadClosure, CheckDerivedConstructResult, CheckMapsWithMigration,
    CheckMapsWithMigrationAndDeopt, CheckNumber, CheckType, CheckUint32IsSmi, CheckValueEqualsString,
    CheckedInternalizedString, CheckedObjectToIndex, ConstInput, Construct, ConstructWithSpreadArgsNoSpreadClosure,
    DeoptInfo, EagerDeoptInfo, ExceptionHandlerInfo, FIXED_INPUT_COUNT_3, Float64Constant, FunctionEntryStackCheck,
    HandleNoHeapWritesInterrupt, HasInPrototypeChain, HoleyFloat64Constant, Input, Int32Constant,
    Int32DivideWithOverflow, Int32ModulusWithOverflow, Int32ToNumber, IntPtrConstant, IntPtrToNumber, LazyDeoptInfo,
    LoadContextSlot, LoadDictionaryField, MaybeGrowFastElements, MigrateMapIfNeeded, Node, NodeBase, Opcode,
    PolymorphicAccessInfo, ReduceInterruptBudgetForLoop, RegisterSnapshot, RootConstant,
    StoreContextSlotWithWriteBarrier, ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToNumberOrNumeric, Uint32Constant,
    Uint32ToNumber, ValueNode, ValueRepresentation,
};
use crate::src::maglev::maglev_regalloc_node_info::RegallocValueNodeInfo;
use crate::src::maglev::x64::maglev_assembler_x64::{
    PushAllHelper, PushReverse, PushWithMasm, TemporaryRegisterScope, TemporaryRegisterScopeSavedData,
};
use crate::src::maglev::x64::maglev_ir_x64::ReduceInterruptBudgetType;
use crate::src::numbers::conversions::double_to_smi_integer;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{ContextCell, ContextCellState, NativeContext};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, WeakHomomorphicFixedArray};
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
            variant_2::<__traits_2<*mut Zone, *mut AccountingAllocator>, UnionZone>::from_0::<*mut Zone, *mut *mut Zone>(
                zone,
            ),
            CodeObjectRequired::new(false),
            unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::new(),
        );
        *(this as *mut *const rt::Table) = rt::table!(MAGLEV_ASSEMBLER_VTABLE);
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
        let deopt_info = NodeBase::eager_deopt_info_mut(node as *mut NodeBase);
        if !matches!(EagerDeoptInfo::reason(deopt_info), DeoptimizeReason::Unknown) {}
        if (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).is_unused() {
            MaglevCodeGenState::push_eager_deopt(Self::code_gen_state(this), deopt_info);
            EagerDeoptInfo::set_reason(deopt_info, reason);
        }
        DeoptInfo::deopt_entry_label(NodeBase::eager_deopt_info_mut(node as *mut NodeBase) as *mut DeoptInfo)
    }

    #[inline]
    pub unsafe fn emit_eager_deopt<NodeT: Copy>(this: *mut Self, node: *mut NodeT, reason: DeoptimizeReason)
    where
        NodeT: EmitEagerDeoptValue,
    {
        AssemblerBase::record_comment(
            this as *mut AssemblerBase,
            string_view::of(c"-- jump to eager deopt"),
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
            string_view::of(c"-- Jump to eager deopt"),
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
            string_view::of(c"-- Jump to eager deopt"),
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
            string_view::of(c"-- Jump to eager deopt"),
            SourceLocation::current(source_location { __ptr: <NodeT as EmitEagerDeoptIfNotSmiValue>::value().p() }),
        );
        Self::jump_if_not_smi(this, object, Self::get_deopt_label::<NodeT>(this, node, reason), LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn make_deferred_code_3<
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
        Args0: Copy,
        T2_4: Copy,
        Args2: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        this: *mut Self,
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U, V, W, X)>,
        args: *mut Y,
        args_2: *mut Z,
        args_3: *mut T2,
        args_4: *mut T2_2,
        args_5: *mut T2_3,
    ) -> *mut Label
    where
        DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U, V, W, X)>, tuple_5<Y, Z, T2, T2_2, T2_3>>:
            NewObjectConversion<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, Args0, *mut T2_4, Args2, *mut T2_5, *mut T2_6>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U, V, W, X)>, tuple_5<Y, Z, T2, T2_2, T2_3>>>(MaglevCompilationInfo::zone(Self::compilation_info(this)), <DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U, V, W, X)>, tuple_5<Y, Z, T2, T2_2, T2_3>> as NewObjectConversion<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, Args0, *mut T2_4, Args2, *mut T2_5, *mut T2_6>>::new(Self::compilation_info(this), TemporaryRegisterScope::copy_for_defer(scratch_scope), deferred_code_gen, *args, *args_2, *args_3, *args_4, *args_5));
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code<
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
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U, V, W)>,
        args: *mut X,
        args_2: *mut Y,
        args_3: *mut Z,
        args_4: *mut T2,
    ) -> *mut Label
    where
        DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U, V, W)>, tuple_4<X, Y, Z, T2>>:
            NewRegisterRegister<T, U, V, W, X, Y, Z, T2, *mut X, *mut T2_2, *mut T2_3, *mut T2_4>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U, V, W)>, tuple_4<X, Y, Z, T2>>>(MaglevCompilationInfo::zone(Self::compilation_info(this)), <DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U, V, W)>, tuple_4<X, Y, Z, T2>> as NewRegisterRegister<T, U, V, W, X, Y, Z, T2, *mut X, *mut T2_2, *mut T2_3, *mut T2_4>>::new(Self::compilation_info(this), TemporaryRegisterScope::copy_for_defer(scratch_scope), deferred_code_gen, *args, *args_2, *args_3, *args_4));
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_ref<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U)>,
        args: *mut V,
        args_2: *mut W,
    ) -> *mut Label
    where
        DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U)>, X>: NewRegister<T, U, V, W, *mut V, *mut Y>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code =
            Zone::make::<DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U)>, X>>(
                MaglevCompilationInfo::zone(Self::compilation_info(this)),
                <DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U)>, X> as NewRegister<
                    T,
                    U,
                    V,
                    W,
                    *mut V,
                    *mut Y,
                >>::new(
                    Self::compilation_info(this),
                    TemporaryRegisterScope::copy_for_defer(scratch_scope),
                    deferred_code_gen,
                    *args,
                    *args_2,
                ),
            );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_4<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, Args2: Copy>(
        this: *mut Self,
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U, V)>,
        args: *mut W,
        args_2: *mut X,
        args_3: *mut Y,
    ) -> *mut Label
    where
        DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U, V)>, tuple<W, X, Y>>:
            NewRegisterWithArgs<T, U, V, W, X, Y, *mut Z, *mut X, Args2>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U, V)>, tuple<W, X, Y>>>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            <DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U, V)>, tuple<W, X, Y>> as NewRegisterWithArgs<
                T,
                U,
                V,
                W,
                X,
                Y,
                *mut Z,
                *mut X,
                Args2,
            >>::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                deferred_code_gen,
                *args,
                *args_2,
                *args_3,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_ref_2<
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
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U, V, u8, W, X)>,
        args: *mut Y,
        args_2: *mut Z,
        args_3: *mut T2,
        args_4: *mut Register,
        args_5: *mut T2_2,
        args_6: *mut T2_3,
    ) -> *mut Label
    where
        DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U, V, u8, W, X)>, tuple_6<Y, Z, T2, Register, T2_2, T2_3>>:
            NewBuiltinStringPrototypeCharCodeOrCodePointAtMode<
                    T,
                    U,
                    V,
                    W,
                    X,
                    Y,
                    Z,
                    T2,
                    T2_2,
                    T2_3,
                    *mut Y,
                    *mut Z,
                    *mut T2,
                    *mut T2_2,
                    *mut T2_3,
                >,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<
            DeferredCodeInfoImpl<
                Option<unsafe fn(*mut Self, T, U, V, u8, W, X)>,
                tuple_6<Y, Z, T2, Register, T2_2, T2_3>,
            >,
        >(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            <DeferredCodeInfoImpl<
                Option<unsafe fn(*mut Self, T, U, V, u8, W, X)>,
                tuple_6<Y, Z, T2, Register, T2_2, T2_3>,
            > as NewBuiltinStringPrototypeCharCodeOrCodePointAtMode<
                T,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_2,
                T2_3,
                *mut Y,
                *mut Z,
                *mut T2,
                *mut T2_2,
                *mut T2_3,
            >>::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                deferred_code_gen,
                *args,
                *args_2,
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
    pub unsafe fn make_deferred_code_2<T: Copy>(
        this: *mut Self,
        deferred_code_gen: Option<unsafe fn(*mut Self, *mut T)>,
        args: *mut *mut T,
    ) -> *mut Label
    where
        DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, *mut T)>, tuple_1_2<*mut T>>: New<T>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, *mut T)>, tuple_1_2<*mut T>>>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            <DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, *mut T)>, tuple_1_2<*mut T>> as New<T>>::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                deferred_code_gen,
                *args,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    /// Note this doesn't take capturing lambdas by design, since state may
    /// change until `deferred_code_gen` is actually executed. Use either a
    /// non-capturing lambda, or a plain function pointer.
    #[inline]
    pub unsafe fn jump_to_deferred_if_ref<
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
        Args0: Copy,
        Args2: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U, V, W, X)>,
        args: *mut Y,
        args_2: *mut Z,
        args_3: *mut T2,
        args_4: *mut T2_2,
        args_5: *mut T2_3,
    ) where
        Option<unsafe fn(*mut Self, T, U, V, W, X)>:
            JumpToDeferredIfValue_2<Args0, *mut Z, Args2, *mut T2_4, *mut T2_3>,
        DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U, V, W, X)>, tuple_5<Y, Z, T2, T2_2, T2_3>>:
            NewObjectConversion<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, Args0, *mut Z, Args2, *mut T2_4, *mut T2_3>,
    {
        if FlagValues::CODE_COMMENTS.to_bool() {
            AssemblerBase::record_comment(
                this as *mut AssemblerBase,
                string_view::of(c"-- Jump to deferred code"),
                SourceLocation::current(source_location {
                    __ptr: <Option<unsafe fn(*mut Self, T, U, V, W, X)> as JumpToDeferredIfValue_2<
                        Args0,
                        *mut Z,
                        Args2,
                        *mut T2_4,
                        *mut T2_3,
                    >>::value()
                    .p(),
                }),
            );
        }
        Self::jump_if(
            this,
            cond,
            Self::make_deferred_code_3::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, Args0, Z, Args2, T2_4, T2_3>(
                this,
                deferred_code_gen,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
            ),
            LabelDistance::Far,
        );
    }

    #[inline]
    pub unsafe fn jump_to_deferred_if_condition<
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
        Args3: Copy,
    >(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U, V, W)>,
        args: *mut X,
        args_2: *mut Y,
        args_3: *mut Z,
        args_4: T2,
    ) where
        Option<unsafe fn(*mut Self, T, U, V, W)>: JumpToDeferredIfValue_3<*mut X, *mut T2_2, *mut T2_3, Args3>,
        Self: MakeDeferredCode<
                T,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                Option<unsafe fn(*mut Self, T, U, V, W)>,
                *mut X,
                *mut T2_2,
                *mut T2_3,
                Args3,
            >,
    {
        if FlagValues::CODE_COMMENTS.to_bool() {
            AssemblerBase::record_comment(
                this as *mut AssemblerBase,
                string_view::of(c"-- Jump to deferred code"),
                SourceLocation::current(source_location {
                    __ptr: <Option<unsafe fn(*mut Self, T, U, V, W)> as JumpToDeferredIfValue_3<
                        *mut X,
                        *mut T2_2,
                        *mut T2_3,
                        Args3,
                    >>::value()
                    .p(),
                }),
            );
        }
        Self::jump_if(
            this,
            cond,
            <Self as MakeDeferredCode<
                T,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                Option<unsafe fn(*mut Self, T, U, V, W)>,
                *mut X,
                *mut T2_2,
                *mut T2_3,
                Args3,
            >>::make_deferred_code(this, deferred_code_gen, args, args_2, args_3, args_4),
            LabelDistance::Far,
        );
    }

    #[inline]
    pub unsafe fn jump_to_deferred_if<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U, V)>,
        args: *mut W,
        args_2: *mut X,
        args_3: *mut Y,
    ) where
        Option<unsafe fn(*mut Self, T, U, V)>: JumpToDeferredIfValue<*mut W, *mut X, *mut Z>,
        DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U, V)>, tuple<W, X, Y>>:
            NewRegisterWithArgs<T, U, V, W, X, Y, *mut W, *mut X, *mut Z>,
    {
        if FlagValues::CODE_COMMENTS.to_bool() {
            AssemblerBase::record_comment(
                this as *mut AssemblerBase,
                string_view::of(c"-- Jump to deferred code"),
                SourceLocation::current(source_location {
                    __ptr:
                        <Option<unsafe fn(*mut Self, T, U, V)> as JumpToDeferredIfValue<*mut W, *mut X, *mut Z>>::value(
                        )
                        .p(),
                }),
            );
        }
        Self::jump_if(
            this,
            cond,
            Self::make_deferred_code_4::<T, U, V, W, X, Y, W, *mut Z>(this, deferred_code_gen, args, args_2, args_3),
            LabelDistance::Far,
        );
    }

    #[inline]
    pub unsafe fn jump_to_deferred_if_2<T: Copy>(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: Option<unsafe fn(*mut Self, *mut T)>,
        args: *mut *mut T,
    ) where
        Option<unsafe fn(*mut Self, *mut T)>: JumpToDeferredIfValue_4,
        DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, *mut T)>, tuple_1_2<*mut T>>: New<T>,
    {
        if FlagValues::CODE_COMMENTS.to_bool() {
            AssemblerBase::record_comment(
                this as *mut AssemblerBase,
                string_view::of(c"-- Jump to deferred code"),
                SourceLocation::current(source_location {
                    __ptr: <Option<unsafe fn(*mut Self, *mut T)> as JumpToDeferredIfValue_4>::value().p(),
                }),
            );
        }
        Self::jump_if(this, cond, Self::make_deferred_code_2::<T>(this, deferred_code_gen, args), LabelDistance::Far);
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
        *mut Self: MoveArgumentsForBuiltinNativeContextInput<Args0, T, Args2, Args3, U, BUILTIN, Args1, Args4, V, W>,
    {
        <*mut Self as MoveArgumentsForBuiltinNativeContextInput<
            Args0,
            T,
            Args2,
            Args3,
            U,
            BUILTIN,
            Args1,
            Args4,
            V,
            W,
        >>::move_arguments_for_builtin(this, args, args_2, args_3, args_4, args_5);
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
        Y: Copy,
        Z: Copy,
    >(
        this: *mut Self,
        args: *mut T,
        args_2: *mut U,
        args_3: *mut V,
    ) where
        *mut Self: MoveArgumentsForBuiltinWith2Args<T, U, V, BUILTIN, Args0, Args1, Args2, W, N, M, X, Y, Z>,
    {
        <*mut Self as MoveArgumentsForBuiltinWith2Args<T, U, V, BUILTIN, Args0, Args1, Args2, W, N, M, X, Y, Z>>::move_arguments_for_builtin(this, args, args_2, args_3);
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
        X: Copy,
    >(
        this: *mut Self,
        args: *mut T,
        args_2: *mut U,
    ) where
        *mut Self: MoveArgumentsForBuiltinWithArgs<T, U, BUILTIN, Args0, Args1, V, N, M, W, X>,
    {
        <*mut Self as MoveArgumentsForBuiltinWithArgs<T, U, BUILTIN, Args0, Args1, V, N, M, W, X>>::move_arguments_for_builtin(this, args, args_2);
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
        *mut Self: MoveArgumentsForBuiltinNativeContext<Args0, T, Args2, Args3, BUILTIN, Args1, U>,
    {
        <*mut Self as MoveArgumentsForBuiltinNativeContext<Args0, T, Args2, Args3, BUILTIN, Args1, U>>::move_arguments_for_builtin(this, args, args_2, args_3, args_4);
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
        *mut Self: MoveArgumentsForBuiltinWith6Args<Args1, Args3, Args5, Args6, BUILTIN, T>,
    {
        <*mut Self as MoveArgumentsForBuiltinWith6Args<Args1, Args3, Args5, Args6, BUILTIN, T>>::move_arguments_for_builtin(this, args, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::call_builtin(this, BUILTIN);
    }

    #[inline]
    pub unsafe fn call_builtin_args_3<T: Copy, const BUILTIN: i32, Args0: Copy, U: Copy>(this: *mut Self, args: *mut T)
    where
        *mut Self: MoveArgumentsForBuiltin<T, BUILTIN, Args0, U>,
    {
        <*mut Self as MoveArgumentsForBuiltin<T, BUILTIN, Args0, U>>::move_arguments_for_builtin(this, args);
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
        *const tuple_5<T, U, Args3, TaggedTaggedIndex, Handle<FeedbackVector>>: TupleForEachWithIndexImpl<
                MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Args1, Args2, Args3>,
                *mut MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Args1, Args2, Args3>,
            >,
    {
        move_arguments_for_builtin_tagged_index::<T, U, Args3, BUILTIN, Args1, Args2>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::call_builtin(this, BUILTIN);
    }
}

pub const LOAD_SIZE_I32: i32 = size_of::<u32>() as i32;

pub const LOAD_SIZE_ELEMENTS_KIND: i32 = size_of::<u8>() as i32;

impl ValueIsCompressed {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::ValueIsCompressed as u32 {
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
            MacroAssembler::load_root(p0 as *mut MacroAssembler, rt::same_bytes(p1), RootIndex::from_raw(p2))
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
        for deopt in rt::values(
            vector::<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>>::begin(range).__i,
            vector::<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>>::end(range).__i,
        ) {
            if DeoptInfo::deopt_entry_label(deopt as *mut DeoptInfo) == label {
                return true;
            }
        }
        false
    }
}

pub trait EmitEagerDeoptValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait EmitEagerDeoptIfValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait EmitEagerDeoptIfSmiValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait EmitEagerDeoptIfNotSmiValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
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

rt::forward!(RepeatIterator as Dec: dec(this: *mut Self) -> *mut Self = Self::dec);

pub unsafe fn repeat_value(val: Register, count: i32) -> iterator_range<RepeatIterator> {
    make_iterator_range::<RepeatIterator>(RepeatIterator::new(val, 0), RepeatIterator::new(val, count))
}

// General helpers.

#[inline]
pub unsafe fn to_condition(cond: AssertCondition) -> Condition {
    match cond {
        AssertCondition::Equal => Condition::EQUAL,
        AssertCondition::NotEqual => Condition::NOT_EQUAL,
        AssertCondition::LessThan => Condition::LESS_THAN,
        AssertCondition::LessThanEqual => Condition::LESS_THAN_EQUAL,
        AssertCondition::GreaterThan => Condition::GREATER_THAN,
        AssertCondition::GreaterThanEqual => Condition::GREATER_THAN_EQUAL,
        AssertCondition::UnsignedLessThan => Condition::UNSIGNED_LESS_THAN,
        AssertCondition::UnsignedLessThanEqual => Condition::UNSIGNED_LESS_THAN_EQUAL,
        AssertCondition::UnsignedGreaterThan => Condition::UNSIGNED_GREATER_THAN,
        AssertCondition::UnsignedGreaterThanEqual => Condition::UNSIGNED_GREATER_THAN_EQUAL,
    }
}

#[inline]
pub unsafe fn condition_for(operation: Operation) -> Condition {
    match operation {
        Operation::Equal | Operation::StrictEqual => Condition::EQUAL,
        Operation::LessThan => Condition::LESS_THAN,
        Operation::LessThanOrEqual => Condition::LESS_THAN_EQUAL,
        Operation::GreaterThan => Condition::GREATER_THAN,
        Operation::GreaterThanOrEqual => Condition::GREATER_THAN_EQUAL,
        _ => unreachable!(),
    }
}

#[inline]
pub unsafe fn unsigned_condition_for(operation: Operation) -> Condition {
    match operation {
        Operation::Equal | Operation::StrictEqual => Condition::EQUAL,
        Operation::LessThan => Condition::UNSIGNED_LESS_THAN,
        Operation::LessThanOrEqual => Condition::UNSIGNED_LESS_THAN_EQUAL,
        Operation::GreaterThan => Condition::UNSIGNED_GREATER_THAN,
        Operation::GreaterThanOrEqual => Condition::UNSIGNED_GREATER_THAN_EQUAL,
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

pub unsafe fn copy_for_deferred_mut<T: Copy>(compilation_info: *mut MaglevCompilationInfo, value: T) -> T {
    CopyForDeferredByValue::<T>::copy(compilation_info, value)
}

pub unsafe fn copy_for_deferred_mut_map_compare(
    compilation_info: *mut MaglevCompilationInfo,
    value: *mut MapCompare,
) -> MapCompare {
    CopyForDeferredByValue::<MapCompare>::copy(compilation_info, *value)
}

pub unsafe fn copy_for_deferred_copy<T: Copy>(compilation_info: *mut MaglevCompilationInfo, value: T) -> T {
    CopyForDeferredByValue::<T>::copy(compilation_info, value)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCodeInfoImpl<Function, T> {
    pub base: DeferredCodeInfo,
    pub function: Function,
    pub args: T,
    pub deferred_scratch: TemporaryRegisterScopeSavedData,
}

pub type DeferredCodeInfoImpl_2 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>,
    TupleObjectConversionRegister,
>;

pub type DeferredCodeInfoImpl_3 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize)>,
    TupleRegisterRegister,
>;

pub type DeferredCodeInfoImpl_4 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>,
    TupleRegisterRegisterSnapshot,
>;

pub type DeferredCodeInfoImpl_5 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber)>,
    TupleRegisterZoneLabelRef,
>;

pub type DeferredCodeInfoImpl_6 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>,
    tuple_4<Register, Register, *mut LoadContextSlot, ZoneLabelRef>,
>;

pub type DeferredCodeInfoImpl_7 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
    TupleRegisterMapRef,
>;

pub type DeferredCodeInfoImpl_8 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex)>,
    tuple_4<Register, Register, ZoneLabelRef, *mut CheckedObjectToIndex>,
>;

pub type DeferredCodeInfoImpl_9 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber)>,
    tuple_4<Register, Register, ZoneLabelRef, *mut IntPtrToNumber>,
>;

pub type DeferredCodeInfoImpl_10 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber)>,
    tuple_4<Register, Register, ZoneLabelRef, *mut Uint32ToNumber>,
>;

pub type DeferredCodeInfoImpl_11 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
    tuple_4<Register, Register, ZoneLabelRef, ZoneLabelRef>,
>;

pub type DeferredCodeInfoImpl_12 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
    tuple<Register, ZoneLabelRef, ZoneLabelRef>,
>;

pub type DeferredCodeInfoImpl_13 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>,
    tuple<XMMRegister, Register, ZoneLabelRef>,
>;

pub type DeferredCodeInfoImpl_14 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
    tuple_4<XMMRegister, Register, ZoneLabelRef, ZoneLabelRef>,
>;

pub type DeferredCodeInfoImpl_15 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>,
    TupleBuiltinStringPrototypeCharCodeOrCodePointAtModeRegisterSnapshot,
>;

pub type DeferredCodeInfoImpl_16 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>,
    tuple<*mut CheckValueEqualsString, ZoneLabelRef, DeoptimizeReason>,
>;

pub type DeferredCodeInfoImpl_17 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
    TupleRegisterSnapshotZoneLabelRefI32,
>;

pub type DeferredCodeInfoImpl_18 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
    TupleRegisterSnapshotZoneLabelRefRegister,
>;

pub type DeferredCodeInfoImpl_19 = DeferredCodeInfoImpl<
    Option<
        unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    >,
    TupleRegisterSnapshotRegisterRegister,
>;

pub type DeferredCodeInfoImpl_20 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt)>,
    tuple<RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt>,
>;

pub type DeferredCodeInfoImpl_21 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>,
    TupleRegisterSnapshotRegisterZoneLabelRef,
>;

pub type DeferredCodeInfoImpl_22 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
    TupleRegisterSnapshotMigrateMapIfNeeded,
>;

pub type DeferredCodeInfoImpl_23 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration)>,
    tuple_4<RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration>,
>;

pub type DeferredCodeInfoImpl_24 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>,
    TupleZoneLabelRefRegisterSnapshotI32,
>;

pub type DeferredCodeInfoImpl_25 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>,
    TupleZoneLabelRefRegisterSnapshotI32_2,
>;

pub type DeferredCodeInfoImpl_26 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements)>,
    TupleZoneLabelRefMaybeGrowFastElements,
>;

pub type DeferredCodeInfoImpl_27 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>,
    TupleZoneLabelRefRegisterSnapshotRegister,
>;

pub type DeferredCodeInfoImpl_28 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow)>,
    tuple_4<ZoneLabelRef, Register, Register, *mut Int32ModulusWithOverflow>,
>;

pub type DeferredCodeInfoImpl_29 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>,
    tuple_4<ZoneLabelRef, Register, Register, RegisterSnapshot>,
>;

pub type DeferredCodeInfoImpl_30 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>,
    tuple<ZoneLabelRef, Register, *mut Int32DivideWithOverflow>,
>;

pub type DeferredCodeInfoImpl_31 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>,
    tuple<ZoneLabelRef, Register, *mut Int32ModulusWithOverflow>,
>;

pub type DeferredCodeInfoImpl_32 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>,
    tuple_4<ZoneLabelRef, *mut CheckedInternalizedString, Register, Register>,
>;

pub type DeferredCodeInfoImpl_33 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>,
    tuple_4<ZoneLabelRef, *mut FunctionEntryStackCheck, Builtin, i32>,
>;

pub type DeferredCodeInfoImpl_34 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)>,
    TupleZoneLabelRefRegister,
>;

pub type DeferredCodeInfoImpl_35 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
    tuple<ZoneLabelRef, *mut Node, ReduceInterruptBudgetType>,
>;

pub type DeferredCodeInfoImpl_36 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
    TupleZoneLabelRefFeedbackSlot,
>;

pub type DeferredCodeInfoImpl_37 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>,
    tuple<ZoneLabelRef, ZoneLabelRef, Register>,
>;

impl DeferredCodeInfoImpl_2 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>,
        args: ObjectConversion,
        args_2: Register,
        args_3: Register,
        args_4: *mut ToNumberOrNumeric,
        args_5: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleObjectConversionRegister::with_5_u(
                copy_for_deferred::<ObjectConversion>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_mut::<Register>(compilation_info, args_3),
                copy_for_deferred::<*mut ToNumberOrNumeric>(compilation_info, args_4),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_5),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_VTABLE);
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
            *mut TupleMaglevAssemblerToNumberOrNumeric,
            *mut Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>,
            TupleMaglevAssemblerToNumberOrNumeric,
            0,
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
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_3 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<
            unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
        >,
        args: Register,
        args_2: Register,
        args_3: Register,
        args_4: Register,
        args_5: *mut StoreContextSlotWithWriteBarrier,
        args_6: ZoneLabelRef,
        args_7: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterRegister::new_0(
                copy_for_deferred_mut::<Register>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_mut::<Register>(compilation_info, args_3),
                copy_for_deferred_mut::<Register>(compilation_info, args_4),
                copy_for_deferred::<*mut StoreContextSlotWithWriteBarrier>(compilation_info, args_5),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_6),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_7),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref_2::<u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, Register, Register, ZoneLabelRef>(
            (*this).function,
            &mut tuple_cat_maglev_assembler_register::<
                Register,
                Register,
                *mut StoreContextSlotWithWriteBarrier,
                ZoneLabelRef,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_4 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>,
        args: Register,
        args_2: Register,
        args_3: Register,
        args_4: RegisterSnapshot,
        args_5: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterRegisterSnapshot::with_5_u(
                copy_for_deferred_mut::<Register>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_mut::<Register>(compilation_info, args_3),
                copy_for_deferred_copy::<RegisterSnapshot>(compilation_info, args_4),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_5),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_3_VTABLE);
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
            *mut TupleMaglevAssemblerRegisterSnapshotRegister,
            *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>,
            TupleMaglevAssemblerRegisterSnapshotRegister,
            0,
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
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_5 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber)>,
        args: Register,
        args_2: Register,
        args_3: Register,
        args_4: ZoneLabelRef,
        args_5: *mut Int32ToNumber,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterZoneLabelRef::with_5_u(
                copy_for_deferred_mut::<Register>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred::<Register>(compilation_info, args_3),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_4),
                copy_for_deferred::<*mut Int32ToNumber>(compilation_info, args_5),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_4_VTABLE);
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
            *mut TupleMaglevAssemblerZoneLabelRefRegister,
            *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber)>,
            TupleMaglevAssemblerZoneLabelRefRegister,
            0,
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
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_6 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>,
        args: Register,
        args_2: Register,
        args_3: *mut LoadContextSlot,
        args_4: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::<Register, Register, *mut LoadContextSlot, ZoneLabelRef>::with_4_u(
                copy_for_deferred_mut::<Register>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred::<*mut LoadContextSlot>(compilation_info, args_3),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_4),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_5_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref::<u8, u8, *mut LoadContextSlot, usize, Register, Register, *mut LoadContextSlot, ZoneLabelRef>(
            (*this).function,
            &mut tuple_cat_tuple_tuple_2::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple_4<Register, Register, *mut LoadContextSlot, ZoneLabelRef>,
                *mut MaglevAssembler,
                Register,
                Register,
                *mut LoadContextSlot,
                ZoneLabelRef,
                *mut *mut MaglevAssembler,
                *mut Register,
                *mut Register,
                *mut *mut LoadContextSlot,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_4,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_7 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
        args: Register,
        args_2: Register,
        args_3: RegisterSnapshot,
        args_4: MapRef,
        args_5: bool,
        args_6: ZoneLabelRef,
        args_7: optional<Register>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterMapRef::new_0(
                copy_for_deferred_mut::<Register>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_copy::<RegisterSnapshot>(compilation_info, args_3),
                copy_for_deferred_copy::<MapRef>(compilation_info, args_4),
                copy_for_deferred_mut::<bool>(compilation_info, args_5),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_6),
                copy_for_deferred_mut::<optional<Register>>(compilation_info, args_7),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_6_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref_2::<RegisterSnapshot, usize, bool, u16, RegisterSnapshot, MapRef, optional<Register>>(
            (*this).function,
            &mut tuple_cat_maglev_assembler_register::<RegisterSnapshot, MapRef, bool, optional<Register>>(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_8 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex)>,
        args: Register,
        args_2: Register,
        args_3: ZoneLabelRef,
        args_4: *mut CheckedObjectToIndex,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::<Register, Register, ZoneLabelRef, *mut CheckedObjectToIndex>::with_4_u(
                copy_for_deferred_mut::<Register>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_3),
                copy_for_deferred::<*mut CheckedObjectToIndex>(compilation_info, args_4),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_7_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref::<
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
            &mut tuple_cat_tuple_tuple_2::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple_4<Register, Register, ZoneLabelRef, *mut CheckedObjectToIndex>,
                *mut MaglevAssembler,
                Register,
                Register,
                ZoneLabelRef,
                *mut CheckedObjectToIndex,
                *mut *mut MaglevAssembler,
                *mut Register,
                *mut Register,
                *mut ZoneLabelRef,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_4,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_9 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber)>,
        args: Register,
        args_2: Register,
        args_3: ZoneLabelRef,
        args_4: *mut IntPtrToNumber,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::<Register, Register, ZoneLabelRef, *mut IntPtrToNumber>::with_4_u(
                copy_for_deferred_mut::<Register>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_3),
                copy_for_deferred::<*mut IntPtrToNumber>(compilation_info, args_4),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_8_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref::<u8, u8, usize, *mut IntPtrToNumber, Register, Register, ZoneLabelRef, *mut IntPtrToNumber>(
            (*this).function,
            &mut tuple_cat_tuple_tuple_2::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple_4<Register, Register, ZoneLabelRef, *mut IntPtrToNumber>,
                *mut MaglevAssembler,
                Register,
                Register,
                ZoneLabelRef,
                *mut IntPtrToNumber,
                *mut *mut MaglevAssembler,
                *mut Register,
                *mut Register,
                *mut ZoneLabelRef,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_4,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_10 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber)>,
        args: Register,
        args_2: Register,
        args_3: ZoneLabelRef,
        args_4: *mut Uint32ToNumber,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::<Register, Register, ZoneLabelRef, *mut Uint32ToNumber>::with_4_u(
                copy_for_deferred_mut::<Register>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_3),
                copy_for_deferred::<*mut Uint32ToNumber>(compilation_info, args_4),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_9_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref::<u8, u8, usize, *mut Uint32ToNumber, Register, Register, ZoneLabelRef, *mut Uint32ToNumber>(
            (*this).function,
            &mut tuple_cat_tuple_tuple_2::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple_4<Register, Register, ZoneLabelRef, *mut Uint32ToNumber>,
                *mut MaglevAssembler,
                Register,
                Register,
                ZoneLabelRef,
                *mut Uint32ToNumber,
                *mut *mut MaglevAssembler,
                *mut Register,
                *mut Register,
                *mut ZoneLabelRef,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_4,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_11 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
        args: Register,
        args_2: Register,
        args_3: ZoneLabelRef,
        args_4: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::<Register, Register, ZoneLabelRef, ZoneLabelRef>::with_4_u(
                copy_for_deferred_mut::<Register>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_3),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_4),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_10_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref::<u8, u8, usize, usize, Register, Register, ZoneLabelRef, ZoneLabelRef>(
            (*this).function,
            &mut tuple_cat_tuple_tuple_2::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple_4<Register, Register, ZoneLabelRef, ZoneLabelRef>,
                *mut MaglevAssembler,
                Register,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
                *mut *mut MaglevAssembler,
                *mut Register,
                *mut Register,
                *mut ZoneLabelRef,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_4,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl
    DeferredCodeInfoImpl<
        Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
        crate::src::copies::lib::tuple::TupleRegisterZoneLabelRef,
    >
{
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
        args: Register,
        args_2: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: crate::src::copies::lib::tuple::TupleRegisterZoneLabelRef::new(
                copy_for_deferred_mut::<Register>(compilation_info, args),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_2),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_11_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_6::<
            Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
            *mut tuple<*mut MaglevAssembler, Register, ZoneLabelRef>,
            *mut Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
            tuple<*mut MaglevAssembler, Register, ZoneLabelRef>,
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
            &mut tuple_cat_tuple_tuple_3::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                crate::src::copies::lib::tuple::TupleRegisterZoneLabelRef,
                *mut MaglevAssembler,
                Register,
                ZoneLabelRef,
                *mut *mut MaglevAssembler,
                *mut Register,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_2,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_12 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
        args: Register,
        args_2: ZoneLabelRef,
        args_3: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::<Register, ZoneLabelRef, ZoneLabelRef>::with_3_u(
                copy_for_deferred_mut::<Register>(compilation_info, args),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_2),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_3),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_12_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_3::<
            Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
            *mut tuple_4<*mut MaglevAssembler, Register, ZoneLabelRef, ZoneLabelRef>,
            *mut Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
            tuple_4<*mut MaglevAssembler, Register, ZoneLabelRef, ZoneLabelRef>,
        >(
            (*this).function,
            &mut tuple_cat_tuple::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple<Register, ZoneLabelRef, ZoneLabelRef>,
                *mut MaglevAssembler,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
                *mut *mut MaglevAssembler,
                *mut Register,
                *mut ZoneLabelRef,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple<Register, ZoneLabelRef, ZoneLabelRef>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_3,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_13 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>,
        args: XMMRegister,
        args_2: Register,
        args_3: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::<XMMRegister, Register, ZoneLabelRef>::with_3_u(
                copy_for_deferred_mut::<XMMRegister>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_3),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_13_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_3::<
            Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>,
            *mut tuple_4<*mut MaglevAssembler, XMMRegister, Register, ZoneLabelRef>,
            *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>,
            tuple_4<*mut MaglevAssembler, XMMRegister, Register, ZoneLabelRef>,
        >(
            (*this).function,
            &mut tuple_cat_tuple::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple<XMMRegister, Register, ZoneLabelRef>,
                *mut MaglevAssembler,
                XMMRegister,
                Register,
                ZoneLabelRef,
                *mut *mut MaglevAssembler,
                *mut XMMRegister,
                *mut Register,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple<XMMRegister, Register, ZoneLabelRef>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_3,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_14 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
        args: XMMRegister,
        args_2: Register,
        args_3: ZoneLabelRef,
        args_4: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::<XMMRegister, Register, ZoneLabelRef, ZoneLabelRef>::with_4_u(
                copy_for_deferred_mut::<XMMRegister>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_3),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_4),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_14_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref::<u8, u8, usize, usize, XMMRegister, Register, ZoneLabelRef, ZoneLabelRef>(
            (*this).function,
            &mut tuple_cat_tuple_tuple_2::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple_4<XMMRegister, Register, ZoneLabelRef, ZoneLabelRef>,
                *mut MaglevAssembler,
                XMMRegister,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
                *mut *mut MaglevAssembler,
                *mut XMMRegister,
                *mut Register,
                *mut ZoneLabelRef,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_4,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_15 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>,
        args: BuiltinStringPrototypeCharCodeOrCodePointAtMode,
        args_2: RegisterSnapshot,
        args_3: ZoneLabelRef,
        args_4: Register,
        args_5: Register,
        args_6: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleBuiltinStringPrototypeCharCodeOrCodePointAtModeRegisterSnapshot::new_0(
                copy_for_deferred_mut::<BuiltinStringPrototypeCharCodeOrCodePointAtMode>(compilation_info, args),
                copy_for_deferred_mut::<RegisterSnapshot>(compilation_info, args_2),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_3),
                copy_for_deferred_mut::<Register>(compilation_info, args_4),
                copy_for_deferred_mut::<Register>(compilation_info, args_5),
                copy_for_deferred_mut::<Register>(compilation_info, args_6),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_15_VTABLE);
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
            *mut TupleMaglevAssemblerRegisterRegister,
            *mut Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>,
            TupleMaglevAssemblerRegisterRegister,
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
            &mut tuple_cat_maglev_assembler_tuple_2::<
                BuiltinStringPrototypeCharCodeOrCodePointAtMode,
                RegisterSnapshot,
                ZoneLabelRef,
                Register,
                Register,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl
    DeferredCodeInfoImpl<
        Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>,
        tuple_1_2<*mut CheckDerivedConstructResult>,
    >
{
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
            args: tuple_1_2::<*mut CheckDerivedConstructResult>::new_2(copy_for_deferred::<
                *mut CheckDerivedConstructResult,
            >(compilation_info, args)),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_16_VTABLE);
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
            0,
            0,
            (),
            (),
            (),
            (),
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut CheckDerivedConstructResult>,
                tuple_2<*mut MaglevAssembler, *mut CheckDerivedConstructResult>,
                tuple_2<*mut *mut MaglevAssembler, *mut *mut CheckDerivedConstructResult>,
                *mut CheckDerivedConstructResult,
                tuple_1_2<*mut *mut MaglevAssembler>,
                *mut *mut MaglevAssembler,
                *mut CheckDerivedConstructResult,
                *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_16 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>,
        args: *mut CheckValueEqualsString,
        args_2: ZoneLabelRef,
        args_3: DeoptimizeReason,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::<*mut CheckValueEqualsString, ZoneLabelRef, DeoptimizeReason>::with_3_u(
                copy_for_deferred::<*mut CheckValueEqualsString>(compilation_info, args),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_2),
                copy_for_deferred::<DeoptimizeReason>(compilation_info, args_3),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_17_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_3::<
            Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>,
            *mut tuple_4<*mut MaglevAssembler, *mut CheckValueEqualsString, ZoneLabelRef, DeoptimizeReason>,
            *mut Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>,
            tuple_4<*mut MaglevAssembler, *mut CheckValueEqualsString, ZoneLabelRef, DeoptimizeReason>,
        >(
            (*this).function,
            &mut tuple_cat_tuple::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple<*mut CheckValueEqualsString, ZoneLabelRef, DeoptimizeReason>,
                *mut MaglevAssembler,
                *mut CheckValueEqualsString,
                ZoneLabelRef,
                DeoptimizeReason,
                *mut *mut MaglevAssembler,
                *mut *mut CheckValueEqualsString,
                *mut ZoneLabelRef,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple<*mut CheckValueEqualsString, ZoneLabelRef, DeoptimizeReason>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_3,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_17 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
        args: RegisterSnapshot,
        args_2: Register,
        args_3: Builtin,
        args_4: i32,
        args_5: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterSnapshotZoneLabelRefI32::with_5_u(
                copy_for_deferred_mut::<RegisterSnapshot>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred::<Builtin>(compilation_info, args_3),
                copy_for_deferred_mut::<i32>(compilation_info, args_4),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_5),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_18_VTABLE);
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
            *mut TupleMaglevAssemblerI32RegisterSnapshot,
            *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
            TupleMaglevAssemblerI32RegisterSnapshot,
            0,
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
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_18 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
        args: RegisterSnapshot,
        args_2: Register,
        args_3: Builtin,
        args_4: Register,
        args_5: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterSnapshotZoneLabelRefRegister::with_5_u(
                copy_for_deferred_mut::<RegisterSnapshot>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred::<Builtin>(compilation_info, args_3),
                copy_for_deferred_mut::<Register>(compilation_info, args_4),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_5),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_19_VTABLE);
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
            *mut TupleMaglevAssemblerRegisterZoneLabelRef,
            *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
            TupleMaglevAssemblerRegisterZoneLabelRef,
            0,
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
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_19 {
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
        args_2: Register,
        args_3: Register,
        args_4: Register,
        args_5: Register,
        args_6: Register,
        args_7: *mut HasInPrototypeChain,
        args_8: ZoneLabelRef,
        args_9: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterSnapshotRegisterRegister::new(
                copy_for_deferred_copy::<RegisterSnapshot>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_mut::<Register>(compilation_info, args_3),
                copy_for_deferred_mut::<Register>(compilation_info, args_4),
                copy_for_deferred_mut::<Register>(compilation_info, args_5),
                copy_for_deferred_mut::<Register>(compilation_info, args_6),
                copy_for_deferred::<*mut HasInPrototypeChain>(compilation_info, args_7),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_8),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_9),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_20_VTABLE);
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
            &mut tuple_cat(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_20 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<
            unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt),
        >,
        args: RegisterSnapshot,
        args_2: *mut MapCompare,
        args_3: *mut CheckMapsWithMigrationAndDeopt,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::<RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt>::with_3_u_map_compare(
                copy_for_deferred_copy::<RegisterSnapshot>(compilation_info, args),
                &mut copy_for_deferred_mut_map_compare(compilation_info, args_2),
                copy_for_deferred::<*mut CheckMapsWithMigrationAndDeopt>(compilation_info, args_3),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_21_VTABLE);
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
            &mut tuple_cat_2(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_21 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>,
        args: RegisterSnapshot,
        args_2: ZoneLabelRef,
        args_3: Register,
        args_4: Register,
        args_5: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterSnapshotRegisterZoneLabelRef::with_5_u(
                copy_for_deferred_mut::<RegisterSnapshot>(compilation_info, args),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_2),
                copy_for_deferred_mut::<Register>(compilation_info, args_3),
                copy_for_deferred_mut::<Register>(compilation_info, args_4),
                copy_for_deferred_mut::<Register>(compilation_info, args_5),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_22_VTABLE);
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
            *mut TupleMaglevAssemblerRegisterRegister_3,
            *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>,
            TupleMaglevAssemblerRegisterRegister_3,
            0,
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
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_22 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
        args: RegisterSnapshot,
        args_2: ZoneLabelRef,
        args_3: Register,
        args_4: Register,
        args_5: *mut MigrateMapIfNeeded,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterSnapshotMigrateMapIfNeeded::with_5_u(
                copy_for_deferred_mut::<RegisterSnapshot>(compilation_info, args),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_2),
                copy_for_deferred_mut::<Register>(compilation_info, args_3),
                copy_for_deferred_mut::<Register>(compilation_info, args_4),
                copy_for_deferred::<*mut MigrateMapIfNeeded>(compilation_info, args_5),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_23_VTABLE);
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
            *mut TupleMaglevAssemblerRegisterMigrateMapIfNeeded,
            *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
            TupleMaglevAssemblerRegisterMigrateMapIfNeeded,
            0,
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
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_23 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<
            unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration),
        >,
        args: RegisterSnapshot,
        args_2: ZoneLabelRef,
        args_3: *mut MapCompare,
        args_4: *mut CheckMapsWithMigration,
    ) -> Self {
        let mut this = Self { base: DeferredCodeInfo::new(), function, args: tuple_4::<RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration>::with_4_u_move_map_compare(copy_for_deferred_mut::<RegisterSnapshot>(compilation_info, args), copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_2), &mut copy_for_deferred_mut_map_compare(compilation_info, args_3), copy_for_deferred::<*mut CheckMapsWithMigration>(compilation_info, args_4)), deferred_scratch };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_24_VTABLE);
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
            &mut tuple_cat_3(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl
    DeferredCodeInfoImpl<
        Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>,
        tuple_1_2<*mut ThrowIfNotCallable>,
    >
{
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
            args: tuple_1_2::<*mut ThrowIfNotCallable>::new_2(copy_for_deferred::<*mut ThrowIfNotCallable>(
                compilation_info,
                args,
            )),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_25_VTABLE);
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
            0,
            0,
            (),
            (),
            (),
            (),
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut ThrowIfNotCallable>,
                tuple_2<*mut MaglevAssembler, *mut ThrowIfNotCallable>,
                tuple_2<*mut *mut MaglevAssembler, *mut *mut ThrowIfNotCallable>,
                *mut ThrowIfNotCallable,
                tuple_1_2<*mut *mut MaglevAssembler>,
                *mut *mut MaglevAssembler,
                *mut ThrowIfNotCallable,
                *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl
    DeferredCodeInfoImpl<
        Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>,
        tuple_1_2<*mut ThrowIfNotSuperConstructor>,
    >
{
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
            args: tuple_1_2::<*mut ThrowIfNotSuperConstructor>::new_2(copy_for_deferred::<
                *mut ThrowIfNotSuperConstructor,
            >(compilation_info, args)),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_26_VTABLE);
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
            0,
            0,
            (),
            (),
            (),
            (),
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut ThrowIfNotSuperConstructor>,
                tuple_2<*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor>,
                tuple_2<*mut *mut MaglevAssembler, *mut *mut ThrowIfNotSuperConstructor>,
                *mut ThrowIfNotSuperConstructor,
                tuple_1_2<*mut *mut MaglevAssembler>,
                *mut *mut MaglevAssembler,
                *mut ThrowIfNotSuperConstructor,
                *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl
    DeferredCodeInfoImpl<
        Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>,
        tuple_1_2<*mut ThrowReferenceErrorIfTdzHole>,
    >
{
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
            args: tuple_1_2::<*mut ThrowReferenceErrorIfTdzHole>::new_2(copy_for_deferred::<
                *mut ThrowReferenceErrorIfTdzHole,
            >(compilation_info, args)),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_27_VTABLE);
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
            0,
            0,
            (),
            (),
            (),
            (),
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut ThrowReferenceErrorIfTdzHole>,
                tuple_2<*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole>,
                tuple_2<*mut *mut MaglevAssembler, *mut *mut ThrowReferenceErrorIfTdzHole>,
                *mut ThrowReferenceErrorIfTdzHole,
                tuple_1_2<*mut *mut MaglevAssembler>,
                *mut *mut MaglevAssembler,
                *mut ThrowReferenceErrorIfTdzHole,
                *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl
    DeferredCodeInfoImpl<
        Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>,
        tuple_1_2<*mut ThrowSuperAlreadyCalledIfNotTdzHole>,
    >
{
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
            args: tuple_1_2::<*mut ThrowSuperAlreadyCalledIfNotTdzHole>::new_2(copy_for_deferred::<
                *mut ThrowSuperAlreadyCalledIfNotTdzHole,
            >(compilation_info, args)),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_28_VTABLE);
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
            0,
            0,
            (),
            (),
            (),
            (),
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut ThrowSuperAlreadyCalledIfNotTdzHole>,
                tuple_2<*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole>,
                tuple_2<*mut *mut MaglevAssembler, *mut *mut ThrowSuperAlreadyCalledIfNotTdzHole>,
                *mut ThrowSuperAlreadyCalledIfNotTdzHole,
                tuple_1_2<*mut *mut MaglevAssembler>,
                *mut *mut MaglevAssembler,
                *mut ThrowSuperAlreadyCalledIfNotTdzHole,
                *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl
    DeferredCodeInfoImpl<
        Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>,
        tuple_1_2<*mut ThrowSuperNotCalledIfTdzHole>,
    >
{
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
            args: tuple_1_2::<*mut ThrowSuperNotCalledIfTdzHole>::new_2(copy_for_deferred::<
                *mut ThrowSuperNotCalledIfTdzHole,
            >(compilation_info, args)),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_29_VTABLE);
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
            0,
            0,
            (),
            (),
            (),
            (),
        >(
            (*this).function,
            &mut tuple_cat_tuple_tuple::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut ThrowSuperNotCalledIfTdzHole>,
                tuple_2<*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole>,
                tuple_2<*mut *mut MaglevAssembler, *mut *mut ThrowSuperNotCalledIfTdzHole>,
                *mut ThrowSuperNotCalledIfTdzHole,
                tuple_1_2<*mut *mut MaglevAssembler>,
                *mut *mut MaglevAssembler,
                *mut ThrowSuperNotCalledIfTdzHole,
                *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_24 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>,
        args: ZoneLabelRef,
        args_2: Register,
        args_3: i32,
        args_4: Register,
        args_5: RegisterSnapshot,
        args_6: TrustedPointerTag,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRefRegisterSnapshotI32::new_0(
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_mut::<i32>(compilation_info, args_3),
                copy_for_deferred_mut::<Register>(compilation_info, args_4),
                copy_for_deferred_mut::<RegisterSnapshot>(compilation_info, args_5),
                copy_for_deferred_mut::<TrustedPointerTag>(compilation_info, args_6),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_30_VTABLE);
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
            *mut TupleMaglevAssemblerRegisterRegisterSnapshot,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>,
            TupleMaglevAssemblerRegisterRegisterSnapshot,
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
            &mut tuple_cat_maglev_assembler_tuple_2::<ZoneLabelRef, Register, i32, RegisterSnapshot, TrustedPointerTag>(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_25 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>,
        args: ZoneLabelRef,
        args_2: Register,
        args_3: i32,
        args_4: Register,
        args_5: RegisterSnapshot,
        args_6: ValueIsCompressed,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRefRegisterSnapshotI32_2::new_0(
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_mut::<i32>(compilation_info, args_3),
                copy_for_deferred_mut::<Register>(compilation_info, args_4),
                copy_for_deferred_mut::<RegisterSnapshot>(compilation_info, args_5),
                copy_for_deferred_mut::<ValueIsCompressed>(compilation_info, args_6),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_31_VTABLE);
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
            *mut TupleMaglevAssemblerRegisterRegisterSnapshot_2,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>,
            TupleMaglevAssemblerRegisterRegisterSnapshot_2,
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
            &mut tuple_cat_maglev_assembler_tuple_2::<ZoneLabelRef, Register, i32, RegisterSnapshot, ValueIsCompressed>(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_26 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements)>,
        args: ZoneLabelRef,
        args_2: Register,
        args_3: Register,
        args_4: Register,
        args_5: *mut MaybeGrowFastElements,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRefMaybeGrowFastElements::with_5_u(
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_mut::<Register>(compilation_info, args_3),
                copy_for_deferred_mut::<Register>(compilation_info, args_4),
                copy_for_deferred::<*mut MaybeGrowFastElements>(compilation_info, args_5),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_32_VTABLE);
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
            *mut TupleMaglevAssemblerRegisterMaybeGrowFastElements,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements)>,
            TupleMaglevAssemblerRegisterMaybeGrowFastElements,
            0,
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
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_27 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>,
        args: ZoneLabelRef,
        args_2: Register,
        args_3: Register,
        args_4: Register,
        args_5: RegisterSnapshot,
        args_6: ValueIsCompressed,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRefRegisterSnapshotRegister::new_0(
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_mut::<Register>(compilation_info, args_3),
                copy_for_deferred_mut::<Register>(compilation_info, args_4),
                copy_for_deferred_mut::<RegisterSnapshot>(compilation_info, args_5),
                copy_for_deferred_mut::<ValueIsCompressed>(compilation_info, args_6),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_33_VTABLE);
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
            *mut TupleMaglevAssemblerRegisterRegisterSnapshot_3,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>,
            TupleMaglevAssemblerRegisterRegisterSnapshot_3,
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
            &mut tuple_cat_maglev_assembler_tuple_2::<
                ZoneLabelRef,
                Register,
                Register,
                RegisterSnapshot,
                ValueIsCompressed,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_28 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow)>,
        args: ZoneLabelRef,
        args_2: Register,
        args_3: Register,
        args_4: *mut Int32ModulusWithOverflow,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::<ZoneLabelRef, Register, Register, *mut Int32ModulusWithOverflow>::with_4_u(
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_mut::<Register>(compilation_info, args_3),
                copy_for_deferred::<*mut Int32ModulusWithOverflow>(compilation_info, args_4),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_34_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref::<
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
            &mut tuple_cat_tuple_tuple_2::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple_4<ZoneLabelRef, Register, Register, *mut Int32ModulusWithOverflow>,
                *mut MaglevAssembler,
                ZoneLabelRef,
                Register,
                Register,
                *mut Int32ModulusWithOverflow,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                *mut Register,
                *mut Register,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_4,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_29 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>,
        args: ZoneLabelRef,
        args_2: Register,
        args_3: Register,
        args_4: RegisterSnapshot,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::<ZoneLabelRef, Register, Register, RegisterSnapshot>::with_4_u(
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred_mut::<Register>(compilation_info, args_3),
                copy_for_deferred_mut::<RegisterSnapshot>(compilation_info, args_4),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_35_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref::<usize, u8, u8, RegisterSnapshot, ZoneLabelRef, Register, Register, RegisterSnapshot>(
            (*this).function,
            &mut tuple_cat_tuple_tuple_2::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple_4<ZoneLabelRef, Register, Register, RegisterSnapshot>,
                *mut MaglevAssembler,
                ZoneLabelRef,
                Register,
                Register,
                RegisterSnapshot,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                *mut Register,
                *mut Register,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_4,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_30 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>,
        args: ZoneLabelRef,
        args_2: Register,
        args_3: *mut Int32DivideWithOverflow,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::<ZoneLabelRef, Register, *mut Int32DivideWithOverflow>::with_3_u(
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred::<*mut Int32DivideWithOverflow>(compilation_info, args_3),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_36_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_3::<
            Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>,
            *mut tuple_4<*mut MaglevAssembler, ZoneLabelRef, Register, *mut Int32DivideWithOverflow>,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>,
            tuple_4<*mut MaglevAssembler, ZoneLabelRef, Register, *mut Int32DivideWithOverflow>,
        >(
            (*this).function,
            &mut tuple_cat_tuple::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple<ZoneLabelRef, Register, *mut Int32DivideWithOverflow>,
                *mut MaglevAssembler,
                ZoneLabelRef,
                Register,
                *mut Int32DivideWithOverflow,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                *mut Register,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple<ZoneLabelRef, Register, *mut Int32DivideWithOverflow>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_3,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_31 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>,
        args: ZoneLabelRef,
        args_2: Register,
        args_3: *mut Int32ModulusWithOverflow,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::<ZoneLabelRef, Register, *mut Int32ModulusWithOverflow>::with_3_u(
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_mut::<Register>(compilation_info, args_2),
                copy_for_deferred::<*mut Int32ModulusWithOverflow>(compilation_info, args_3),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_37_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_3::<
            Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>,
            *mut tuple_4<*mut MaglevAssembler, ZoneLabelRef, Register, *mut Int32ModulusWithOverflow>,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>,
            tuple_4<*mut MaglevAssembler, ZoneLabelRef, Register, *mut Int32ModulusWithOverflow>,
        >(
            (*this).function,
            &mut tuple_cat_tuple::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple<ZoneLabelRef, Register, *mut Int32ModulusWithOverflow>,
                *mut MaglevAssembler,
                ZoneLabelRef,
                Register,
                *mut Int32ModulusWithOverflow,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                *mut Register,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple<ZoneLabelRef, Register, *mut Int32ModulusWithOverflow>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_3,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_32 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>,
        args: ZoneLabelRef,
        args_2: *mut CheckedInternalizedString,
        args_3: Register,
        args_4: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::<ZoneLabelRef, *mut CheckedInternalizedString, Register, Register>::with_4_u(
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred::<*mut CheckedInternalizedString>(compilation_info, args_2),
                copy_for_deferred_mut::<Register>(compilation_info, args_3),
                copy_for_deferred_mut::<Register>(compilation_info, args_4),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_38_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref::<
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
            &mut tuple_cat_tuple_tuple_2::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple_4<ZoneLabelRef, *mut CheckedInternalizedString, Register, Register>,
                *mut MaglevAssembler,
                ZoneLabelRef,
                *mut CheckedInternalizedString,
                Register,
                Register,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                *mut *mut CheckedInternalizedString,
                *mut Register,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_4,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_33 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>,
        args: ZoneLabelRef,
        args_2: *mut FunctionEntryStackCheck,
        args_3: Builtin,
        args_4: i32,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::<ZoneLabelRef, *mut FunctionEntryStackCheck, Builtin, i32>::with_4_u(
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred::<*mut FunctionEntryStackCheck>(compilation_info, args_2),
                copy_for_deferred_mut::<Builtin>(compilation_info, args_3),
                copy_for_deferred_copy::<i32>(compilation_info, args_4),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_39_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_fn_ref::<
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
            &mut tuple_cat_tuple_tuple_2::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple_4<ZoneLabelRef, *mut FunctionEntryStackCheck, Builtin, i32>,
                *mut MaglevAssembler,
                ZoneLabelRef,
                *mut FunctionEntryStackCheck,
                Builtin,
                i32,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                *mut *mut FunctionEntryStackCheck,
                *mut Builtin,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_4,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_34 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)>,
        args: ZoneLabelRef,
        args_2: *mut LoadDictionaryField,
        args_3: Register,
        args_4: Register,
        args_5: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRefRegister::with_5_u(
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred::<*mut LoadDictionaryField>(compilation_info, args_2),
                copy_for_deferred_mut::<Register>(compilation_info, args_3),
                copy_for_deferred_mut::<Register>(compilation_info, args_4),
                copy_for_deferred_mut::<Register>(compilation_info, args_5),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_40_VTABLE);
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
            *mut TupleMaglevAssemblerRegisterRegister_4,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)>,
            TupleMaglevAssemblerRegisterRegister_4,
            0,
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
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl<Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>, TupleZoneLabelRef> {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>,
        args: ZoneLabelRef,
        args_2: *mut HandleNoHeapWritesInterrupt,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRef::new(
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred::<*mut HandleNoHeapWritesInterrupt>(compilation_info, args_2),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_41_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_6::<
            Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>,
            *mut tuple<*mut MaglevAssembler, ZoneLabelRef, *mut Node>,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>,
            tuple<*mut MaglevAssembler, ZoneLabelRef, *mut Node>,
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
            &mut tuple_cat_tuple_tuple_3::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                TupleZoneLabelRef,
                *mut MaglevAssembler,
                ZoneLabelRef,
                *mut Node,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_2,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_35 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
        args: ZoneLabelRef,
        args_2: *mut Node,
        args_3: ReduceInterruptBudgetType,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::<ZoneLabelRef, *mut Node, ReduceInterruptBudgetType>::with_3_u(
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_mut::<*mut Node>(compilation_info, args_2),
                copy_for_deferred_mut::<ReduceInterruptBudgetType>(compilation_info, args_3),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_42_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_3::<
            Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
            *mut tuple_4<*mut MaglevAssembler, ZoneLabelRef, *mut Node, ReduceInterruptBudgetType>,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
            tuple_4<*mut MaglevAssembler, ZoneLabelRef, *mut Node, ReduceInterruptBudgetType>,
        >(
            (*this).function,
            &mut tuple_cat_tuple::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple<ZoneLabelRef, *mut Node, ReduceInterruptBudgetType>,
                *mut MaglevAssembler,
                ZoneLabelRef,
                *mut Node,
                ReduceInterruptBudgetType,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                *mut *mut Node,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple<ZoneLabelRef, *mut Node, ReduceInterruptBudgetType>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_3,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_36 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
        args: ZoneLabelRef,
        args_2: *mut ReduceInterruptBudgetForLoop,
        args_3: Register,
        args_4: Register,
        args_5: FeedbackSlot,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRefFeedbackSlot::with_5_u(
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_mut::<*mut ReduceInterruptBudgetForLoop>(compilation_info, args_2),
                copy_for_deferred_mut::<Register>(compilation_info, args_3),
                copy_for_deferred_mut::<Register>(compilation_info, args_4),
                copy_for_deferred_mut::<FeedbackSlot>(compilation_info, args_5),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_43_VTABLE);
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
            *mut TupleMaglevAssemblerRegisterFeedbackSlot,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
            TupleMaglevAssemblerRegisterFeedbackSlot,
            0,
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
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

impl DeferredCodeInfoImpl_37 {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>,
        args: ZoneLabelRef,
        args_2: ZoneLabelRef,
        args_3: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::<ZoneLabelRef, ZoneLabelRef, Register>::with_3_u(
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args),
                copy_for_deferred_mut::<ZoneLabelRef>(compilation_info, args_2),
                copy_for_deferred_mut::<Register>(compilation_info, args_3),
            ),
            deferred_scratch,
        };
        this.base.vptr = rt::table!(DEFERRED_CODE_INFO_IMPL_44_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, masm: *mut MaglevAssembler) {
        rt::object!(
            scratch_scope =
                TemporaryRegisterScope::construct_with_saved_data(masm, &raw const (*this).deferred_scratch)
        );
        apply_3::<
            Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>,
            *mut tuple_4<*mut MaglevAssembler, ZoneLabelRef, ZoneLabelRef, Register>,
            *mut Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>,
            tuple_4<*mut MaglevAssembler, ZoneLabelRef, ZoneLabelRef, Register>,
        >(
            (*this).function,
            &mut tuple_cat_tuple::<
                *mut tuple_1_2<*mut MaglevAssembler>,
                tuple<ZoneLabelRef, ZoneLabelRef, Register>,
                *mut MaglevAssembler,
                ZoneLabelRef,
                ZoneLabelRef,
                Register,
                *mut *mut MaglevAssembler,
                *mut ZoneLabelRef,
                *mut ZoneLabelRef,
                __integer_sequence_0,
                tuple_1_2<*mut MaglevAssembler>,
                tuple<ZoneLabelRef, ZoneLabelRef, Register>,
                tuple_1_2<*mut *mut MaglevAssembler>,
                __integer_sequence_3,
                *mut *mut MaglevAssembler,
                *mut MaglevAssembler,
            >(
                &mut make_tuple_13::<*mut MaglevAssembler, tuple_1_2<*mut MaglevAssembler>, *mut *mut MaglevAssembler>(
                    masm,
                ),
                &raw mut (*this).args,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCodeInfoImplVtable<Function, T> {
    pub generate: unsafe fn(*mut DeferredCodeInfoImpl<Function, T>, *mut MaglevAssembler),
}

pub type DeferredCodeInfoImplVtable_2 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>,
    TupleObjectConversionRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_2 { generate: DeferredCodeInfoImpl_2::generate },
    },));

pub type DeferredCodeInfoImplVtable_3 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize)>,
    TupleRegisterRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_2_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_3>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_3 { generate: DeferredCodeInfoImpl_3::generate },
    },));

pub type DeferredCodeInfoImplVtable_4 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>,
    TupleRegisterRegisterSnapshot,
>;

pub static DEFERRED_CODE_INFO_IMPL_3_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_4>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_4 { generate: DeferredCodeInfoImpl_4::generate },
    },));

pub type DeferredCodeInfoImplVtable_5 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber)>,
    TupleRegisterZoneLabelRef,
>;

pub static DEFERRED_CODE_INFO_IMPL_4_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_5>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_5 { generate: DeferredCodeInfoImpl_5::generate },
    },));

pub type DeferredCodeInfoImplVtable_6 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>,
    tuple_4<Register, Register, *mut LoadContextSlot, ZoneLabelRef>,
>;

pub static DEFERRED_CODE_INFO_IMPL_5_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_6>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_6 { generate: DeferredCodeInfoImpl_6::generate },
    },));

pub type DeferredCodeInfoImplVtable_7 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
    TupleRegisterMapRef,
>;

pub static DEFERRED_CODE_INFO_IMPL_6_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_7>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_7 { generate: DeferredCodeInfoImpl_7::generate },
    },));

pub type DeferredCodeInfoImplVtable_8 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex)>,
    tuple_4<Register, Register, ZoneLabelRef, *mut CheckedObjectToIndex>,
>;

pub static DEFERRED_CODE_INFO_IMPL_7_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_8>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_8 { generate: DeferredCodeInfoImpl_8::generate },
    },));

pub type DeferredCodeInfoImplVtable_9 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber)>,
    tuple_4<Register, Register, ZoneLabelRef, *mut IntPtrToNumber>,
>;

pub static DEFERRED_CODE_INFO_IMPL_8_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_9>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_9 { generate: DeferredCodeInfoImpl_9::generate },
    },));

pub type DeferredCodeInfoImplVtable_10 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber)>,
    tuple_4<Register, Register, ZoneLabelRef, *mut Uint32ToNumber>,
>;

pub static DEFERRED_CODE_INFO_IMPL_9_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_10>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_10 { generate: DeferredCodeInfoImpl_10::generate },
    },));

pub type DeferredCodeInfoImplVtable_11 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
    tuple_4<Register, Register, ZoneLabelRef, ZoneLabelRef>,
>;

pub static DEFERRED_CODE_INFO_IMPL_10_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_11>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_11 { generate: DeferredCodeInfoImpl_11::generate },
    },));

pub static DEFERRED_CODE_INFO_IMPL_11_VTABLE: rt::Const<(
    rt::VTable<
        DeferredCodeInfoImplVtable<
            Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
            crate::src::copies::lib::tuple::TupleRegisterZoneLabelRef,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtable::<
        Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
        crate::src::copies::lib::tuple::TupleRegisterZoneLabelRef,
    > {
        generate: DeferredCodeInfoImpl::<
            Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
            crate::src::copies::lib::tuple::TupleRegisterZoneLabelRef,
        >::generate,
    },
},));

pub type DeferredCodeInfoImplVtable_12 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
    tuple<Register, ZoneLabelRef, ZoneLabelRef>,
>;

pub static DEFERRED_CODE_INFO_IMPL_12_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_12>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_12 { generate: DeferredCodeInfoImpl_12::generate },
    },));

pub type DeferredCodeInfoImplVtable_13 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>,
    tuple<XMMRegister, Register, ZoneLabelRef>,
>;

pub static DEFERRED_CODE_INFO_IMPL_13_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_13>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_13 { generate: DeferredCodeInfoImpl_13::generate },
    },));

pub type DeferredCodeInfoImplVtable_14 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
    tuple_4<XMMRegister, Register, ZoneLabelRef, ZoneLabelRef>,
>;

pub static DEFERRED_CODE_INFO_IMPL_14_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_14>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_14 { generate: DeferredCodeInfoImpl_14::generate },
    },));

pub type DeferredCodeInfoImplVtable_15 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>,
    TupleBuiltinStringPrototypeCharCodeOrCodePointAtModeRegisterSnapshot,
>;

pub static DEFERRED_CODE_INFO_IMPL_15_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_15>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_15 { generate: DeferredCodeInfoImpl_15::generate },
    },));

pub static DEFERRED_CODE_INFO_IMPL_16_VTABLE: rt::Const<(
    rt::VTable<
        DeferredCodeInfoImplVtable<
            Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>,
            tuple_1_2<*mut CheckDerivedConstructResult>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtable::<
        Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>,
        tuple_1_2<*mut CheckDerivedConstructResult>,
    > {
        generate: DeferredCodeInfoImpl::<
            Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>,
            tuple_1_2<*mut CheckDerivedConstructResult>,
        >::generate,
    },
},));

pub type DeferredCodeInfoImplVtable_16 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>,
    tuple<*mut CheckValueEqualsString, ZoneLabelRef, DeoptimizeReason>,
>;

pub static DEFERRED_CODE_INFO_IMPL_17_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_16>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_16 { generate: DeferredCodeInfoImpl_16::generate },
    },));

pub type DeferredCodeInfoImplVtable_17 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
    TupleRegisterSnapshotZoneLabelRefI32,
>;

pub static DEFERRED_CODE_INFO_IMPL_18_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_17>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_17 { generate: DeferredCodeInfoImpl_17::generate },
    },));

pub type DeferredCodeInfoImplVtable_18 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
    TupleRegisterSnapshotZoneLabelRefRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_19_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_18>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_18 { generate: DeferredCodeInfoImpl_18::generate },
    },));

pub type DeferredCodeInfoImplVtable_19 = DeferredCodeInfoImplVtable<
    Option<
        unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    >,
    TupleRegisterSnapshotRegisterRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_20_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_19>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_19 { generate: DeferredCodeInfoImpl_19::generate },
    },));

pub type DeferredCodeInfoImplVtable_20 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt)>,
    tuple<RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt>,
>;

pub static DEFERRED_CODE_INFO_IMPL_21_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_20>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_20 { generate: DeferredCodeInfoImpl_20::generate },
    },));

pub type DeferredCodeInfoImplVtable_21 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>,
    TupleRegisterSnapshotRegisterZoneLabelRef,
>;

pub static DEFERRED_CODE_INFO_IMPL_22_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_21>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_21 { generate: DeferredCodeInfoImpl_21::generate },
    },));

pub type DeferredCodeInfoImplVtable_22 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
    TupleRegisterSnapshotMigrateMapIfNeeded,
>;

pub static DEFERRED_CODE_INFO_IMPL_23_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_22>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_22 { generate: DeferredCodeInfoImpl_22::generate },
    },));

pub type DeferredCodeInfoImplVtable_23 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration)>,
    tuple_4<RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration>,
>;

pub static DEFERRED_CODE_INFO_IMPL_24_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_23>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_23 { generate: DeferredCodeInfoImpl_23::generate },
    },));

pub static DEFERRED_CODE_INFO_IMPL_25_VTABLE: rt::Const<(
    rt::VTable<
        DeferredCodeInfoImplVtable<
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>,
            tuple_1_2<*mut ThrowIfNotCallable>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtable::<
        Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>,
        tuple_1_2<*mut ThrowIfNotCallable>,
    > {
        generate: DeferredCodeInfoImpl::<
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>,
            tuple_1_2<*mut ThrowIfNotCallable>,
        >::generate,
    },
},));

pub static DEFERRED_CODE_INFO_IMPL_26_VTABLE: rt::Const<(
    rt::VTable<
        DeferredCodeInfoImplVtable<
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>,
            tuple_1_2<*mut ThrowIfNotSuperConstructor>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtable::<
        Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>,
        tuple_1_2<*mut ThrowIfNotSuperConstructor>,
    > {
        generate: DeferredCodeInfoImpl::<
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>,
            tuple_1_2<*mut ThrowIfNotSuperConstructor>,
        >::generate,
    },
},));

pub static DEFERRED_CODE_INFO_IMPL_27_VTABLE: rt::Const<(
    rt::VTable<
        DeferredCodeInfoImplVtable<
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>,
            tuple_1_2<*mut ThrowReferenceErrorIfTdzHole>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtable::<
        Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>,
        tuple_1_2<*mut ThrowReferenceErrorIfTdzHole>,
    > {
        generate: DeferredCodeInfoImpl::<
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>,
            tuple_1_2<*mut ThrowReferenceErrorIfTdzHole>,
        >::generate,
    },
},));

pub static DEFERRED_CODE_INFO_IMPL_28_VTABLE: rt::Const<(
    rt::VTable<
        DeferredCodeInfoImplVtable<
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>,
            tuple_1_2<*mut ThrowSuperAlreadyCalledIfNotTdzHole>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtable::<
        Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>,
        tuple_1_2<*mut ThrowSuperAlreadyCalledIfNotTdzHole>,
    > {
        generate: DeferredCodeInfoImpl::<
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>,
            tuple_1_2<*mut ThrowSuperAlreadyCalledIfNotTdzHole>,
        >::generate,
    },
},));

pub static DEFERRED_CODE_INFO_IMPL_29_VTABLE: rt::Const<(
    rt::VTable<
        DeferredCodeInfoImplVtable<
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>,
            tuple_1_2<*mut ThrowSuperNotCalledIfTdzHole>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredCodeInfoImplVtable::<
        Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>,
        tuple_1_2<*mut ThrowSuperNotCalledIfTdzHole>,
    > {
        generate: DeferredCodeInfoImpl::<
            Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>,
            tuple_1_2<*mut ThrowSuperNotCalledIfTdzHole>,
        >::generate,
    },
},));

pub type DeferredCodeInfoImplVtable_24 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>,
    TupleZoneLabelRefRegisterSnapshotI32,
>;

pub static DEFERRED_CODE_INFO_IMPL_30_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_24>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_24 { generate: DeferredCodeInfoImpl_24::generate },
    },));

pub type DeferredCodeInfoImplVtable_25 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>,
    TupleZoneLabelRefRegisterSnapshotI32_2,
>;

pub static DEFERRED_CODE_INFO_IMPL_31_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_25>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_25 { generate: DeferredCodeInfoImpl_25::generate },
    },));

pub type DeferredCodeInfoImplVtable_26 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements)>,
    TupleZoneLabelRefMaybeGrowFastElements,
>;

pub static DEFERRED_CODE_INFO_IMPL_32_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_26>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_26 { generate: DeferredCodeInfoImpl_26::generate },
    },));

pub type DeferredCodeInfoImplVtable_27 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>,
    TupleZoneLabelRefRegisterSnapshotRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_33_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_27>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_27 { generate: DeferredCodeInfoImpl_27::generate },
    },));

pub type DeferredCodeInfoImplVtable_28 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow)>,
    tuple_4<ZoneLabelRef, Register, Register, *mut Int32ModulusWithOverflow>,
>;

pub static DEFERRED_CODE_INFO_IMPL_34_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_28>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_28 { generate: DeferredCodeInfoImpl_28::generate },
    },));

pub type DeferredCodeInfoImplVtable_29 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>,
    tuple_4<ZoneLabelRef, Register, Register, RegisterSnapshot>,
>;

pub static DEFERRED_CODE_INFO_IMPL_35_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_29>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_29 { generate: DeferredCodeInfoImpl_29::generate },
    },));

pub type DeferredCodeInfoImplVtable_30 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>,
    tuple<ZoneLabelRef, Register, *mut Int32DivideWithOverflow>,
>;

pub static DEFERRED_CODE_INFO_IMPL_36_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_30>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_30 { generate: DeferredCodeInfoImpl_30::generate },
    },));

pub type DeferredCodeInfoImplVtable_31 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>,
    tuple<ZoneLabelRef, Register, *mut Int32ModulusWithOverflow>,
>;

pub static DEFERRED_CODE_INFO_IMPL_37_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_31>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_31 { generate: DeferredCodeInfoImpl_31::generate },
    },));

pub type DeferredCodeInfoImplVtable_32 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>,
    tuple_4<ZoneLabelRef, *mut CheckedInternalizedString, Register, Register>,
>;

pub static DEFERRED_CODE_INFO_IMPL_38_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_32 { generate: DeferredCodeInfoImpl_32::generate },
    },));

pub type DeferredCodeInfoImplVtable_33 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>,
    tuple_4<ZoneLabelRef, *mut FunctionEntryStackCheck, Builtin, i32>,
>;

pub static DEFERRED_CODE_INFO_IMPL_39_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_33>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_33 { generate: DeferredCodeInfoImpl_33::generate },
    },));

pub type DeferredCodeInfoImplVtable_34 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)>,
    TupleZoneLabelRefRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_40_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_34>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_34 { generate: DeferredCodeInfoImpl_34::generate },
    },));

pub static DEFERRED_CODE_INFO_IMPL_41_VTABLE: rt::Const<(
    rt::VTable<
        DeferredCodeInfoImplVtable<Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>, TupleZoneLabelRef>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        DeferredCodeInfoImplVtable::<Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>, TupleZoneLabelRef> {
            generate: DeferredCodeInfoImpl::<
                Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>,
                TupleZoneLabelRef,
            >::generate,
        },
},));

pub type DeferredCodeInfoImplVtable_35 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
    tuple<ZoneLabelRef, *mut Node, ReduceInterruptBudgetType>,
>;

pub static DEFERRED_CODE_INFO_IMPL_42_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_35>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_35 { generate: DeferredCodeInfoImpl_35::generate },
    },));

pub type DeferredCodeInfoImplVtable_36 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
    TupleZoneLabelRefFeedbackSlot,
>;

pub static DEFERRED_CODE_INFO_IMPL_43_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_36>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_36 { generate: DeferredCodeInfoImpl_36::generate },
    },));

pub type DeferredCodeInfoImplVtable_37 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>,
    tuple<ZoneLabelRef, ZoneLabelRef, Register>,
>;

pub static DEFERRED_CODE_INFO_IMPL_44_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtable_37>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredCodeInfoImplVtable_37 { generate: DeferredCodeInfoImpl_37::generate },
    },));

rt::forward!(DeferredCodeInfoImpl_2 as NewObjectConversion<i32, u8, u8, *mut ToNumberOrNumeric, usize, ObjectConversion, Register, Register, *mut ToNumberOrNumeric, ZoneLabelRef, ObjectConversion, *mut Register, *mut Register, *mut ToNumberOrNumeric, *mut ZoneLabelRef>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>, args: ObjectConversion, args_2: Register, args_3: Register, args_4: *mut ToNumberOrNumeric, args_5: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_5 as NewObjectConversion<u8, u8, u8, usize, *mut Int32ToNumber, Register, Register, Register, ZoneLabelRef, *mut Int32ToNumber, *mut Register, *mut Register, Register, *mut ZoneLabelRef, *mut Int32ToNumber>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber)>, args: Register, args_2: Register, args_3: Register, args_4: ZoneLabelRef, args_5: *mut Int32ToNumber) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_6 as NewRegisterRegister<u8, u8, *mut LoadContextSlot, usize, Register, Register, *mut LoadContextSlot, ZoneLabelRef, *mut Register, *mut Register, *mut LoadContextSlot, *mut ZoneLabelRef>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>, args: Register, args_2: Register, args_3: *mut LoadContextSlot, args_4: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_8 as NewRegisterRegister<u8, u8, usize, *mut CheckedObjectToIndex, Register, Register, ZoneLabelRef, *mut CheckedObjectToIndex, *mut Register, *mut Register, *mut ZoneLabelRef, *mut CheckedObjectToIndex>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex)>, args: Register, args_2: Register, args_3: ZoneLabelRef, args_4: *mut CheckedObjectToIndex) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_9 as NewRegisterRegister<u8, u8, usize, *mut IntPtrToNumber, Register, Register, ZoneLabelRef, *mut IntPtrToNumber, *mut Register, *mut Register, *mut ZoneLabelRef, *mut IntPtrToNumber>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber)>, args: Register, args_2: Register, args_3: ZoneLabelRef, args_4: *mut IntPtrToNumber) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_10 as NewRegisterRegister<u8, u8, usize, *mut Uint32ToNumber, Register, Register, ZoneLabelRef, *mut Uint32ToNumber, *mut Register, *mut Register, *mut ZoneLabelRef, *mut Uint32ToNumber>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber)>, args: Register, args_2: Register, args_3: ZoneLabelRef, args_4: *mut Uint32ToNumber) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_11 as NewRegisterRegister<u8, u8, usize, usize, Register, Register, ZoneLabelRef, ZoneLabelRef, *mut Register, *mut Register, *mut ZoneLabelRef, *mut ZoneLabelRef>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>, args: Register, args_2: Register, args_3: ZoneLabelRef, args_4: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl<Option<unsafe fn(*mut MaglevAssembler, u8, usize)>, crate::src::copies::lib::tuple::TupleRegisterZoneLabelRef> as NewRegister<u8, usize, Register, ZoneLabelRef, *mut Register, *mut ZoneLabelRef>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, usize)>, args: Register, args_2: ZoneLabelRef) -> Self = DeferredCodeInfoImpl::<Option<unsafe fn(*mut MaglevAssembler, u8, usize)>, crate::src::copies::lib::tuple::TupleRegisterZoneLabelRef>::new);
rt::forward!(DeferredCodeInfoImpl_12 as NewRegisterWithArgs<u8, usize, usize, Register, ZoneLabelRef, ZoneLabelRef, *mut Register, *mut ZoneLabelRef, *mut ZoneLabelRef>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>, args: Register, args_2: ZoneLabelRef, args_3: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_13 as NewRegisterWithArgs<u8, u8, usize, XMMRegister, Register, ZoneLabelRef, *mut XMMRegister, *mut Register, *mut ZoneLabelRef>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>, args: XMMRegister, args_2: Register, args_3: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_14 as NewRegisterRegister<u8, u8, usize, usize, XMMRegister, Register, ZoneLabelRef, ZoneLabelRef, *mut XMMRegister, *mut Register, *mut ZoneLabelRef, *mut ZoneLabelRef>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>, args: XMMRegister, args_2: Register, args_3: ZoneLabelRef, args_4: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_15 as NewBuiltinStringPrototypeCharCodeOrCodePointAtMode<u32, RegisterSnapshot, usize, u8, u8, BuiltinStringPrototypeCharCodeOrCodePointAtMode, RegisterSnapshot, ZoneLabelRef, Register, Register, *mut BuiltinStringPrototypeCharCodeOrCodePointAtMode, *mut RegisterSnapshot, *mut ZoneLabelRef, *mut Register, *mut Register>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>, args: BuiltinStringPrototypeCharCodeOrCodePointAtMode, args_2: RegisterSnapshot, args_3: ZoneLabelRef, args_4: Register, args_5: Register, args_6: Register) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl<Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>, tuple_1_2<*mut CheckDerivedConstructResult>> as New<CheckDerivedConstructResult>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>, args: *mut CheckDerivedConstructResult) -> Self = DeferredCodeInfoImpl::<Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>, tuple_1_2<*mut CheckDerivedConstructResult>>::new);
rt::forward!(DeferredCodeInfoImpl_16 as NewRegisterWithArgs<*mut CheckValueEqualsString, usize, u8, *mut CheckValueEqualsString, ZoneLabelRef, DeoptimizeReason, *mut CheckValueEqualsString, *mut ZoneLabelRef, DeoptimizeReason>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>, args: *mut CheckValueEqualsString, args_2: ZoneLabelRef, args_3: DeoptimizeReason) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_17 as NewObjectConversion<RegisterSnapshot, u8, Builtin, i32, usize, RegisterSnapshot, Register, Builtin, i32, ZoneLabelRef, *mut RegisterSnapshot, *mut Register, Builtin, *mut i32, *mut ZoneLabelRef>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>, args: RegisterSnapshot, args_2: Register, args_3: Builtin, args_4: i32, args_5: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_18 as NewObjectConversion<RegisterSnapshot, u8, Builtin, u8, usize, RegisterSnapshot, Register, Builtin, Register, ZoneLabelRef, *mut RegisterSnapshot, *mut Register, Builtin, *mut Register, *mut ZoneLabelRef>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>, args: RegisterSnapshot, args_2: Register, args_3: Builtin, args_4: Register, args_5: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_21 as NewObjectConversion<RegisterSnapshot, usize, u8, u8, u8, RegisterSnapshot, ZoneLabelRef, Register, Register, Register, *mut RegisterSnapshot, *mut ZoneLabelRef, *mut Register, *mut Register, *mut Register>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>, args: RegisterSnapshot, args_2: ZoneLabelRef, args_3: Register, args_4: Register, args_5: Register) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_22 as NewObjectConversion<RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded, RegisterSnapshot, ZoneLabelRef, Register, Register, *mut MigrateMapIfNeeded, *mut RegisterSnapshot, *mut ZoneLabelRef, *mut Register, *mut Register, *mut MigrateMapIfNeeded>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>, args: RegisterSnapshot, args_2: ZoneLabelRef, args_3: Register, args_4: Register, args_5: *mut MigrateMapIfNeeded) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl<Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>, tuple_1_2<*mut ThrowIfNotCallable>> as New<ThrowIfNotCallable>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>, args: *mut ThrowIfNotCallable) -> Self = DeferredCodeInfoImpl::<Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>, tuple_1_2<*mut ThrowIfNotCallable>>::new);
rt::forward!(DeferredCodeInfoImpl<Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>, tuple_1_2<*mut ThrowIfNotSuperConstructor>> as New<ThrowIfNotSuperConstructor>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>, args: *mut ThrowIfNotSuperConstructor) -> Self = DeferredCodeInfoImpl::<Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>, tuple_1_2<*mut ThrowIfNotSuperConstructor>>::new);
rt::forward!(DeferredCodeInfoImpl<Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>, tuple_1_2<*mut ThrowReferenceErrorIfTdzHole>> as New<ThrowReferenceErrorIfTdzHole>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>, args: *mut ThrowReferenceErrorIfTdzHole) -> Self = DeferredCodeInfoImpl::<Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>, tuple_1_2<*mut ThrowReferenceErrorIfTdzHole>>::new);
rt::forward!(DeferredCodeInfoImpl<Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>, tuple_1_2<*mut ThrowSuperAlreadyCalledIfNotTdzHole>> as New<ThrowSuperAlreadyCalledIfNotTdzHole>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>, args: *mut ThrowSuperAlreadyCalledIfNotTdzHole) -> Self = DeferredCodeInfoImpl::<Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>, tuple_1_2<*mut ThrowSuperAlreadyCalledIfNotTdzHole>>::new);
rt::forward!(DeferredCodeInfoImpl<Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>, tuple_1_2<*mut ThrowSuperNotCalledIfTdzHole>> as New<ThrowSuperNotCalledIfTdzHole>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>, args: *mut ThrowSuperNotCalledIfTdzHole) -> Self = DeferredCodeInfoImpl::<Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>, tuple_1_2<*mut ThrowSuperNotCalledIfTdzHole>>::new);
rt::forward!(DeferredCodeInfoImpl_24 as NewBuiltinStringPrototypeCharCodeOrCodePointAtMode<usize, u8, i32, RegisterSnapshot, TrustedPointerTag, ZoneLabelRef, Register, i32, RegisterSnapshot, TrustedPointerTag, *mut ZoneLabelRef, *mut Register, *mut i32, *mut RegisterSnapshot, *mut TrustedPointerTag>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>, args: ZoneLabelRef, args_2: Register, args_3: i32, args_4: Register, args_5: RegisterSnapshot, args_6: TrustedPointerTag) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_25 as NewBuiltinStringPrototypeCharCodeOrCodePointAtMode<usize, u8, i32, RegisterSnapshot, u32, ZoneLabelRef, Register, i32, RegisterSnapshot, ValueIsCompressed, *mut ZoneLabelRef, *mut Register, *mut i32, *mut RegisterSnapshot, *mut ValueIsCompressed>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>, args: ZoneLabelRef, args_2: Register, args_3: i32, args_4: Register, args_5: RegisterSnapshot, args_6: ValueIsCompressed) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_26 as NewObjectConversion<usize, u8, u8, u8, *mut MaybeGrowFastElements, ZoneLabelRef, Register, Register, Register, *mut MaybeGrowFastElements, *mut ZoneLabelRef, *mut Register, *mut Register, *mut Register, *mut MaybeGrowFastElements>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements)>, args: ZoneLabelRef, args_2: Register, args_3: Register, args_4: Register, args_5: *mut MaybeGrowFastElements) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_27 as NewBuiltinStringPrototypeCharCodeOrCodePointAtMode<usize, u8, u8, RegisterSnapshot, u32, ZoneLabelRef, Register, Register, RegisterSnapshot, ValueIsCompressed, *mut ZoneLabelRef, *mut Register, *mut Register, *mut RegisterSnapshot, *mut ValueIsCompressed>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>, args: ZoneLabelRef, args_2: Register, args_3: Register, args_4: Register, args_5: RegisterSnapshot, args_6: ValueIsCompressed) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_28 as NewRegisterRegister<usize, u8, u8, *mut Int32ModulusWithOverflow, ZoneLabelRef, Register, Register, *mut Int32ModulusWithOverflow, *mut ZoneLabelRef, *mut Register, *mut Register, *mut Int32ModulusWithOverflow>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow)>, args: ZoneLabelRef, args_2: Register, args_3: Register, args_4: *mut Int32ModulusWithOverflow) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_29 as NewRegisterRegister<usize, u8, u8, RegisterSnapshot, ZoneLabelRef, Register, Register, RegisterSnapshot, *mut ZoneLabelRef, *mut Register, *mut Register, *mut RegisterSnapshot>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>, args: ZoneLabelRef, args_2: Register, args_3: Register, args_4: RegisterSnapshot) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_30 as NewRegisterWithArgs<usize, u8, *mut Int32DivideWithOverflow, ZoneLabelRef, Register, *mut Int32DivideWithOverflow, *mut ZoneLabelRef, *mut Register, *mut Int32DivideWithOverflow>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>, args: ZoneLabelRef, args_2: Register, args_3: *mut Int32DivideWithOverflow) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_31 as NewRegisterWithArgs<usize, u8, *mut Int32ModulusWithOverflow, ZoneLabelRef, Register, *mut Int32ModulusWithOverflow, *mut ZoneLabelRef, *mut Register, *mut Int32ModulusWithOverflow>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>, args: ZoneLabelRef, args_2: Register, args_3: *mut Int32ModulusWithOverflow) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_32 as NewRegisterRegister<usize, *mut CheckedInternalizedString, u8, u8, ZoneLabelRef, *mut CheckedInternalizedString, Register, Register, *mut ZoneLabelRef, *mut CheckedInternalizedString, *mut Register, *mut Register>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>, args: ZoneLabelRef, args_2: *mut CheckedInternalizedString, args_3: Register, args_4: Register) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_34 as NewObjectConversion<usize, *mut LoadDictionaryField, u8, u8, u8, ZoneLabelRef, *mut LoadDictionaryField, Register, Register, Register, *mut ZoneLabelRef, *mut LoadDictionaryField, *mut Register, *mut Register, *mut Register>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)>, args: ZoneLabelRef, args_2: *mut LoadDictionaryField, args_3: Register, args_4: Register, args_5: Register) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl<Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>, TupleZoneLabelRef> as NewRegister<usize, *mut Node, ZoneLabelRef, *mut HandleNoHeapWritesInterrupt, *mut ZoneLabelRef, *mut HandleNoHeapWritesInterrupt>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>, args: ZoneLabelRef, args_2: *mut HandleNoHeapWritesInterrupt) -> Self = DeferredCodeInfoImpl::<Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>, TupleZoneLabelRef>::new);
rt::forward!(DeferredCodeInfoImpl_35 as NewRegisterWithArgs<usize, *mut Node, i32, ZoneLabelRef, *mut Node, ReduceInterruptBudgetType, *mut ZoneLabelRef, *mut *mut Node, *mut ReduceInterruptBudgetType>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>, args: ZoneLabelRef, args_2: *mut Node, args_3: ReduceInterruptBudgetType) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_36 as NewObjectConversion<usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32, ZoneLabelRef, *mut ReduceInterruptBudgetForLoop, Register, Register, FeedbackSlot, *mut ZoneLabelRef, *mut *mut ReduceInterruptBudgetForLoop, *mut Register, *mut Register, *mut FeedbackSlot>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>, args: ZoneLabelRef, args_2: *mut ReduceInterruptBudgetForLoop, args_3: Register, args_4: Register, args_5: FeedbackSlot) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImpl_37 as NewRegisterWithArgs<usize, usize, u8, ZoneLabelRef, ZoneLabelRef, Register, *mut ZoneLabelRef, *mut ZoneLabelRef, *mut Register>: new(compilation_info: *mut MaglevCompilationInfo, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>, args: ZoneLabelRef, args_2: ZoneLabelRef, args_3: Register) -> Self = Self::new);

pub trait NewObjectConversion<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, InArgs0, InArgs1, InArgs2, InArgs3, InArgs4>:
    Sized
{
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, T, U, V, W, X)>,
        args: Y,
        args_2: Z,
        args_3: T2,
        args_4: T2_2,
        args_5: T2_3,
    ) -> Self;
}

pub trait NewRegisterRegister<T, U, V, W, X, Y, Z, T2, InArgs0, InArgs1, InArgs2, InArgs3>: Sized {
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, T, U, V, W)>,
        args: X,
        args_2: Y,
        args_3: Z,
        args_4: T2,
    ) -> Self;
}

pub trait NewRegister<T, U, V, W, InArgs0, InArgs1>: Sized {
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, T, U)>,
        args: V,
        args_2: W,
    ) -> Self;
}

pub trait NewRegisterWithArgs<T, U, V, W, X, Y, InArgs0, InArgs1, InArgs2>: Sized {
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, T, U, V)>,
        args: W,
        args_2: X,
        args_3: Y,
    ) -> Self;
}

pub trait NewBuiltinStringPrototypeCharCodeOrCodePointAtMode<
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    T2,
    T2_2,
    T2_3,
    InArgs0,
    InArgs1,
    InArgs2,
    InArgs4,
    InArgs5,
>: Sized
{
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, T, U, V, u8, W, X)>,
        args: Y,
        args_2: Z,
        args_3: T2,
        args_4: Register,
        args_5: T2_2,
        args_6: T2_3,
    ) -> Self;
}

pub trait New<T>: Sized {
    unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut T)>,
        args: *mut T,
    ) -> Self;
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn make_deferred_code_store_context_slot_with_write_barrier(
        this: *mut Self,
        deferred_code_gen: Option<
            unsafe fn(*mut Self, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
        >,
        args: *mut Register,
        args_2: *mut Register,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *mut *mut StoreContextSlotWithWriteBarrier,
        args_6: *mut ZoneLabelRef,
        args_7: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImpl_3>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            DeferredCodeInfoImpl_3::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                deferred_code_gen,
                *args,
                *args_2,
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
    pub unsafe fn make_deferred_code_zone_label_ref(
        this: *mut Self,
        deferred_code_gen: Option<unsafe fn(*mut Self, u8, u8, u8, RegisterSnapshot, usize)>,
        args: *mut Register,
        args_2: *mut Register,
        args_3: *mut Register,
        args_4: *const RegisterSnapshot,
        args_5: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImpl_4>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            DeferredCodeInfoImpl_4::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                deferred_code_gen,
                *args,
                *args_2,
                *args_3,
                *args_4,
                *args_5,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_bool(
        this: *mut Self,
        deferred_code_gen: Option<unsafe fn(*mut Self, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
        args: *mut Register,
        args_2: *mut Register,
        args_3: *const RegisterSnapshot,
        args_4: *const MapRef,
        args_5: *mut bool,
        args_6: *mut ZoneLabelRef,
        args_7: *mut optional<Register>,
    ) -> *mut Label {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImpl_7>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            DeferredCodeInfoImpl_7::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                deferred_code_gen,
                *args,
                *args_2,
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
    pub unsafe fn make_deferred_code_register(
        this: *mut Self,
        deferred_code_gen: Option<
            unsafe fn(*mut Self, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
        >,
        args: *const RegisterSnapshot,
        args_2: *mut Register,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut Register,
        args_7: *mut *mut HasInPrototypeChain,
        args_8: *mut ZoneLabelRef,
        args_9: *mut ZoneLabelRef,
    ) -> *mut Label {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImpl_19>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            DeferredCodeInfoImpl_19::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                deferred_code_gen,
                *args,
                *args_2,
                *args_3,
                *args_4,
                *args_5,
                *args_6,
                *args_7,
                *args_8,
                *args_9,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_register_snapshot(
        this: *mut Self,
        deferred_code_gen: Option<
            unsafe fn(*mut Self, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt),
        >,
        args: *const RegisterSnapshot,
        args_2: *mut MapCompare,
        args_3: *mut *mut CheckMapsWithMigrationAndDeopt,
    ) -> *mut Label {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImpl_20>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            DeferredCodeInfoImpl_20::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                deferred_code_gen,
                *args,
                args_2,
                *args_3,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_fn_register_snapshot(
        this: *mut Self,
        deferred_code_gen: Option<
            unsafe fn(*mut Self, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration),
        >,
        args: *mut RegisterSnapshot,
        args_2: *mut ZoneLabelRef,
        args_3: *mut MapCompare,
        args_4: *mut *mut CheckMapsWithMigration,
    ) -> *mut Label {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImpl_23>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            DeferredCodeInfoImpl_23::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                deferred_code_gen,
                *args,
                *args_2,
                args_3,
                *args_4,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }

    #[inline]
    pub unsafe fn make_deferred_code_fn_zone_label_ref(
        this: *mut Self,
        deferred_code_gen: Option<unsafe fn(*mut Self, usize, *mut FunctionEntryStackCheck, Builtin, i32)>,
        args: *mut ZoneLabelRef,
        args_2: *mut *mut FunctionEntryStackCheck,
        args_3: *mut Builtin,
        args_4: *const i32,
    ) -> *mut Label {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(this));
        let deferred_code = Zone::make::<DeferredCodeInfoImpl_33>(
            MaglevCompilationInfo::zone(Self::compilation_info(this)),
            DeferredCodeInfoImpl_33::new(
                Self::compilation_info(this),
                TemporaryRegisterScope::copy_for_defer(scratch_scope),
                deferred_code_gen,
                *args,
                *args_2,
                *args_3,
                *args_4,
            ),
        );
        MaglevCodeGenState::push_deferred_code(Self::code_gen_state(this), deferred_code as *mut DeferredCodeInfo);
        &raw mut (*deferred_code).base.deferred_code_label
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy, T2_4: Copy>
    MakeDeferredCode<
        T,
        U,
        V,
        W,
        X,
        Y,
        Z,
        *mut T2,
        Option<unsafe fn(*mut MaglevAssembler, T, U, V, W)>,
        *mut X,
        *mut T2_2,
        *mut T2_3,
        *mut T2_4,
    > for MaglevAssembler
where
    DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U, V, W)>, tuple_4<X, Y, Z, T2>>:
        NewRegisterRegister<T, U, V, W, X, Y, Z, T2, *mut X, *mut T2_2, *mut T2_3, *mut T2_4>,
{
    #[inline(always)]
    unsafe fn make_deferred_code(
        this: *mut Self,
        deferred_code_gen: Option<unsafe fn(*mut MaglevAssembler, T, U, V, W)>,
        args: *mut X,
        args_2: *mut Y,
        args_3: *mut Z,
        args_4: *mut T2,
    ) -> *mut Label {
        MaglevAssembler::make_deferred_code::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            this,
            deferred_code_gen,
            args,
            args_2,
            args_3,
            args_4,
        )
    }
}

rt::forward!(MaglevAssembler as MakeDeferredCode<usize, *mut FunctionEntryStackCheck, Builtin, i32, ZoneLabelRef, *mut FunctionEntryStackCheck, Builtin, *const i32, Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>, *mut ZoneLabelRef, *mut FunctionEntryStackCheck, *mut Builtin, *const i32>: make_deferred_code(this: *mut Self, deferred_code_gen: Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>, args: *mut ZoneLabelRef, args_2: *mut *mut FunctionEntryStackCheck, args_3: *mut Builtin, args_4: *const i32) -> *mut Label = Self::make_deferred_code_fn_zone_label_ref);

pub trait MakeDeferredCode<T, U, V, W, X, Y, Z, T2, Function, Args0, Args1, Args2, Args3>: Sized {
    unsafe fn make_deferred_code(
        this: *mut MaglevAssembler,
        deferred_code_gen: Function,
        args: Args0,
        args_2: *mut Y,
        args_3: *mut Z,
        args_4: T2,
    ) -> *mut Label;
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn jump_to_deferred_if_store_context_slot_with_write_barrier(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: Option<
            unsafe fn(*mut Self, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
        >,
        args: *mut Register,
        args_2: *mut Register,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *mut *mut StoreContextSlotWithWriteBarrier,
        args_6: *mut ZoneLabelRef,
        args_7: *mut ZoneLabelRef,
    ) {
        if FlagValues::CODE_COMMENTS.to_bool() {
            AssemblerBase::record_comment(
                this as *mut AssemblerBase,
                string_view::of(c"-- Jump to deferred code"),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_607_VALUE.p() }),
            );
        }
        Self::jump_if(
            this,
            cond,
            Self::make_deferred_code_store_context_slot_with_write_barrier(
                this,
                deferred_code_gen,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
            ),
            LabelDistance::Far,
        );
    }

    #[inline]
    pub unsafe fn jump_to_deferred_if_register(
        this: *mut Self,
        cond: Condition,
        deferred_code_gen: Option<
            unsafe fn(*mut Self, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
        >,
        args: *const RegisterSnapshot,
        args_2: *mut Register,
        args_3: *mut Register,
        args_4: *mut Register,
        args_5: *mut Register,
        args_6: *mut Register,
        args_7: *mut *mut HasInPrototypeChain,
        args_8: *mut ZoneLabelRef,
        args_9: *mut ZoneLabelRef,
    ) {
        if FlagValues::CODE_COMMENTS.to_bool() {
            AssemblerBase::record_comment(
                this as *mut AssemblerBase,
                string_view::of(c"-- Jump to deferred code"),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_183_VALUE.p() }),
            );
        }
        Self::jump_if(
            this,
            cond,
            Self::make_deferred_code_register(
                this,
                deferred_code_gen,
                args,
                args_2,
                args_3,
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
}

pub trait JumpToDeferredIfValue_2<Args0, Args1, Args2, Args3, Args4>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait JumpToDeferredIfValue_3<Args0, Args1, Args2, Args3>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait JumpToDeferredIfValue<Args0, Args1, Args2>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait JumpToDeferredIfValue_4: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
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
            StaticCallInterfaceDescriptor::<AllocateDescriptor>::get_register_parameter_i32_6(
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

pub trait Move<T, U>: Sized {
    unsafe fn move_(this: *mut MaglevAssembler, dst: T, src: U);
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
        Self::assert_context_cell_state(this, cell, ContextCellState::Smi, Condition::LESS_THAN_EQUAL);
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
                MacroAssemblerBase::can_be_immediate(RootConstant::index(NodeBase::cast_mut::<RootConstant>(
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

pub unsafe fn push_arguments_for_builtin<T: Copy, Descriptor: Copy, Args0: Copy, const N: i32, const M: usize>(
    mut masm: *mut MaglevAssembler,
    mut args: T,
) where
    PushAllHelper<Args0>: PushWithMasm<Args0, M> + PushReverse<Args0, M>,
    *mut T: Get<Args0>,
{
    apply_move_8::<PushArgumentsForBuiltinClosure<Descriptor, Args0>, *mut T, N, (), 0, M>(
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
        PushAllHelper<Args0>: PushWithMasm<Args0, M> + PushReverse<Args0, M>,
    {
        if matches!(StackArgumentOrder::from_raw(N), StackArgumentOrder::DEFAULT) {
            MaglevAssembler::push_3::<Args0, PushAllHelper<Args0>, M>(*(*this).masm, stack_args);
        } else {
            MaglevAssembler::push_reverse::<Args0, M>(*(*this).masm, stack_args);
        }
    }
}

pub type PushArgumentsForBuiltinClosureConstructWithFeedbackDescriptor =
    PushArgumentsForBuiltinClosure<ConstructWithFeedbackDescriptor, transform_view<ArgsFromToClosure<3, Construct>>>;

impl<Args0: Copy, Descriptor: Copy, const N: i32, const M: usize> CallWithAlt<Args0, *mut Args0, N, (), 0, M>
    for PushArgumentsForBuiltinClosure<Descriptor, Args0>
where
    PushAllHelper<Args0>: PushWithMasm<Args0, M> + PushReverse<Args0, M>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, stack_args: Args0) {
        PushArgumentsForBuiltinClosure::<Descriptor, Args0>::call::<N, M>(this, stack_args)
    }
}

pub trait TupleHead<T, const N: usize, U, V>: Sized {
    unsafe fn tuple_head(tpl: Self) -> T;
}

pub trait TupleDrop<T, const N: usize>: Sized {
    unsafe fn tuple_drop(tpl: Self) -> T;
}

pub trait TupleForEachWithIndex<Function, T>: Sized {
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut Function);
}

pub trait TupleForEachWithIndexName<Function, T>: Sized {
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut Function);
}

pub trait TupleForEachWithIndex_2<Function, T>: Sized {
    unsafe fn tuple_for_each_with_index(tpl: Self, function: *mut Function);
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
    args_2: *mut Args1,
    args_3: *mut Args2,
    args_4: *mut Args3,
    args_5: *mut Args4,
) where
    *mut tuple_4<Args1, Args2, Args3, Args4>: TupleForEachWithIndexName<
            MoveArgumentsForBuiltinClosure<BUILTIN, Handle<NativeContext>, Args1, Args2, Args3, Args4>,
            T,
        >,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple =
        tuple_5::<*mut Handle<NativeContext>, *mut Args1, *mut Args2, *mut Args3, *mut Args4>::with_5_u(
            args, args_2, args_3, args_4, args_5,
        );
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        tuple_drop_1_move::<Handle<NativeContext>, Args1, Args2, Args3, *mut Args4, Args4>(&raw mut args_tuple);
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
    <*mut tuple_4<Args1, Args2, Args3, Args4> as TupleForEachWithIndexName<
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
        get_mut_0_8::<*mut Handle<NativeContext>, *mut Args1, *mut Args2, *mut Args3, *mut Args4>(&raw mut args_tuple);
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

pub unsafe fn move_arguments_for_builtin_native_context_2<const BUILTIN: i32, T: Copy>(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_2: *mut Input,
    args_3: *mut Input,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple::<*mut Handle<NativeContext>, *mut Input, *mut Input>::with_3_u(args, args_2, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        tuple_drop::<tuple<*mut Handle<NativeContext>, *mut Input, *mut Input>, TupleInputInput, 1>(
            &raw mut args_tuple,
        );
    // Split args into register and stack args.
    let mut register_args = tuple_head_2::<TupleInputInput, Input, Input>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_input::<BUILTIN, Handle<NativeContext>, T>(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosure_2::<BUILTIN, Handle<NativeContext>, Input, Input> {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
    let context = get_mut_0_4::<*mut Handle<NativeContext>, *mut Input, *mut Input>(&raw mut args_tuple);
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

pub unsafe fn move_arguments_for_builtin_native_context_3<T: Copy, U: Copy, const BUILTIN: i32, Args1: Copy, V: Copy>(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_2: *mut T,
) where
    U: NewWithU<T, *mut T> + template_utils::New<T>,
    *const U: GetOperation<*const T, T>,
    *mut U: TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosure_4<BUILTIN, Handle<NativeContext>, Args1>, V>,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_2::<*mut Handle<NativeContext>, *mut T>::new_0(args, args_2);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_move_2::<Handle<NativeContext>, T, U>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head::<U, T>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    <*mut U as TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosure_4<BUILTIN, Handle<NativeContext>, Args1>, V>>::tuple_for_each_with_index(&raw mut register_args, &mut MoveArgumentsForBuiltinClosure_4::<BUILTIN, Handle<NativeContext>, Args1> { masm: &raw mut masm, _of: std::marker::PhantomData });
    // Set the context last (to avoid clobbering).
    let context = get_mut_0_5::<Handle<NativeContext>, T>(&raw mut args_tuple);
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

pub unsafe fn move_arguments_for_builtin_maglev_assembler_native_context<
    T: Copy,
    U: Copy,
    const BUILTIN: i32,
    Args1: Copy,
    V: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Handle<NativeContext>,
    args_2: *mut T,
    args_3: *mut i32,
    args_4: *mut Handle<U>,
) where
    *mut tuple<T, i32, Handle<U>>: TupleForEachWithIndex<
            MoveArgumentsForBuiltinClosure_3<BUILTIN, Handle<NativeContext>, Args1, i32, Handle<U>>,
            V,
        >,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple =
        tuple_4::<*mut Handle<NativeContext>, *mut T, *mut i32, *mut Handle<U>>::with_4_u(args, args_2, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        tuple_drop_1_move_3::<Handle<NativeContext>, T, i32, Handle<U>>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3::<T, i32, Handle<U>>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    <*mut tuple<T, i32, Handle<U>> as TupleForEachWithIndex<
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
        get_mut_0_tuple_3::<*mut Handle<NativeContext>, *mut T, *mut i32, *mut Handle<U>>(&raw mut args_tuple);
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

pub unsafe fn move_arguments_for_builtin_maglev_assembler_input<
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    const BUILTIN: i32,
    T: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_2: *mut Args1,
    args_3: *mut Args2,
    args_4: *mut Args3,
) where
    *mut tuple<Args1, Args2, Args3>:
        TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_3<BUILTIN, Input, Args1, Args2, Args3>, T>,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple =
        tuple_4::<*mut Input, *mut Args1, *mut Args2, *mut Args3>::with_4_u(args, args_2, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_move_3::<Input, Args1, Args2, Args3>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3::<Args1, Args2, Args3>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    <*mut tuple<Args1, Args2, Args3> as TupleForEachWithIndex<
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
    X: Copy,
    Y: Copy,
    const BUILTIN: i32,
    Args0: Copy,
    Args1: Copy,
    Args2: Copy,
    Z: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut T,
    args_2: *mut U,
    args_3: *mut V,
) where
    *mut tuple<*mut T, *mut U, *mut V>: TupleDrop<W, N>,
    *mut W: TupleHead<W, M, X, Y>
        + TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<BUILTIN, Args0, Args1, Args2>, Z>,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple::<*mut T, *mut U, *mut V>::with_3_u(args, args_2, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        <*mut tuple<*mut T, *mut U, *mut V> as TupleDrop<W, N>>::tuple_drop(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = <*mut W as TupleHead<W, M, X, Y>>::tuple_head(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    <*mut W as TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<BUILTIN, Args0, Args1, Args2>, Z>>::tuple_for_each_with_index(&raw mut register_args, &mut MoveArgumentsForBuiltinClosure_2::<BUILTIN, Args0, Args1, Args2> { masm: &raw mut masm, _of: std::marker::PhantomData });
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_i32_iota_view(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_2: *mut Input,
    args_3: *mut i32,
    args_4: *mut Input,
    args_5: *mut transform_view<CallWithSpreadArgsNoSpreadClosure>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = TupleInputMoveI32IotaView::with_5_u(args, args_2, args_3, args_4, args_5);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_move::<
        Input,
        Input,
        i32,
        Input,
        *mut transform_view<CallWithSpreadArgsNoSpreadClosure>,
        transform_view<CallWithSpreadArgsNoSpreadClosure>,
    >(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = crate::src::copies::base::template_utils::tuple_head(&raw mut args_tuple_without_context);
    let mut stack_args = tuple_drop_input_tuple(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let vararg_stack_args = tuple_drop_i32(&raw mut stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if matches!(CallWithSpreadDescriptor::STACK_ARGUMENT_ORDER, StackArgumentOrder::DEFAULT) {
        push_arguments_for_builtin::<
            TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>>,
            CallWithSpreadDescriptor,
            transform_view<CallWithSpreadArgsNoSpreadClosure>,
            { CallWithSpreadDescriptor::STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, vararg_stack_args);
    } else {
        push_arguments_for_builtin::<
            TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>>,
            CallWithSpreadDescriptor,
            transform_view<CallWithSpreadArgsNoSpreadClosure>,
            { CallWithSpreadDescriptor::STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, vararg_stack_args);
    }
    crate::src::copies::base::template_utils::tuple_for_each_with_index_input(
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
    U: Copy,
    const BUILTIN: i32,
    V: Copy,
>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_2: *mut Args1,
) where
    *mut tuple_2<*mut Input, *mut Args1>: TupleDrop<T, N>,
    *mut T:
        TupleHead<T, M, Input, U> + TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosure_4<BUILTIN, Input, Args1>, V>,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_2::<*mut Input, *mut Args1>::new_0(args, args_2);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        <*mut tuple_2<*mut Input, *mut Args1> as TupleDrop<T, N>>::tuple_drop(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = <*mut T as TupleHead<T, M, Input, U>>::tuple_head(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    <*mut T as TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosure_4<BUILTIN, Input, Args1>, V>>::tuple_for_each_with_index(&raw mut register_args, &mut MoveArgumentsForBuiltinClosure_4::<BUILTIN, Input, Args1> { masm: &raw mut masm, _of: std::marker::PhantomData });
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
    args_2: *mut T,
    args_3: *mut Args2,
    args_4: *mut Args3,
    args_5: U,
) where
    *const tuple_5<*mut Input, *mut T, *mut Args2, *mut Args3, U>: TupleSliceImplNativeContext_2<T, Args2, Args3, V>,
    *mut tuple_4<T, Args2, Args3, V>:
        TupleForEachWithIndexName<MoveArgumentsForBuiltinClosure<BUILTIN, Input, Args1, Args2, Args3, Args4>, W>,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple =
        tuple_5::<*mut Input, *mut T, *mut Args2, *mut Args3, U>::with_5_u(args, args_2, args_3, args_4, args_5);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_move::<Input, T, Args2, Args3, U, V>(&raw mut args_tuple);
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
    <*mut tuple_4<T, Args2, Args3, V> as TupleForEachWithIndexName<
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
    args_2: *mut Input,
    args_3: *mut Input,
    args_4: *mut i32,
    args_5: *mut Input,
    args_6: *mut TaggedTaggedIndex,
    args_7: *mut Handle<FeedbackVector>,
    args_8: *mut transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = TupleInputMoveInputInput::new(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_input_move(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_5::<TupleInputTaggedIndexTaggedI32, Input, Input, i32, Input, TaggedTaggedIndex>(
        &raw mut args_tuple_without_context,
    );
    let mut stack_args = tuple_drop::<
        TupleInputTaggedIndexTaggedI32,
        TupleFeedbackVectorFeedbackVector<transform_view<ConstructWithSpreadArgsNoSpreadClosure>>,
        5,
    >(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_1::<ConstructWithSpreadArgsNoSpreadClosure>(&raw mut stack_args);
    let vararg_stack_args = tuple_drop_1_tuple::<
        TupleFeedbackVectorFeedbackVector<transform_view<ConstructWithSpreadArgsNoSpreadClosure>>,
        TupleI32IotaView<transform_view<ConstructWithSpreadArgsNoSpreadClosure>>,
        transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
        Handle<FeedbackVector>,
    >(&raw mut stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if matches!(ConstructWithSpreadWithFeedbackDescriptor::STACK_ARGUMENT_ORDER, StackArgumentOrder::DEFAULT) {
        push_arguments_for_builtin::<
            TupleHandle<Handle<FeedbackVector>>,
            ConstructWithSpreadWithFeedbackDescriptor,
            Handle<FeedbackVector>,
            { ConstructWithSpreadWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, fixed_stack_args);
        push_arguments_for_builtin::<
            TupleI32IotaView<transform_view<ConstructWithSpreadArgsNoSpreadClosure>>,
            ConstructWithSpreadWithFeedbackDescriptor,
            transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
            { ConstructWithSpreadWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, vararg_stack_args);
    } else {
        push_arguments_for_builtin::<
            TupleI32IotaView<transform_view<ConstructWithSpreadArgsNoSpreadClosure>>,
            ConstructWithSpreadWithFeedbackDescriptor,
            transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
            { ConstructWithSpreadWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, vararg_stack_args);
        push_arguments_for_builtin::<
            TupleHandle<Handle<FeedbackVector>>,
            ConstructWithSpreadWithFeedbackDescriptor,
            Handle<FeedbackVector>,
            { ConstructWithSpreadWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, fixed_stack_args);
    }
    tuple_for_each_with_index_tuple_ref_4::<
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

pub unsafe fn move_arguments_for_builtin_i32(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_2: *mut Input,
    args_3: *mut Input,
    args_4: *mut i32,
    args_5: *mut i32,
    args_6: *mut Handle<FeedbackVector>,
    args_7: *mut transform_view<ArgsFromToClosure<3, Construct>>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple =
        TupleInputMoveI32MoveFeedbackVector::new_0(args, args_2, args_3, args_4, args_5, args_6, args_7);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        tuple_drop_1_input::<Input, i32, Handle<FeedbackVector>, transform_view<ArgsFromToClosure<3, Construct>>>(
            &raw mut args_tuple,
        );
    // Split args into register and stack args.
    let mut register_args =
        tuple_head_4::<TupleInputFeedbackVectorHandleI32, Input, Input, i32, i32>(&raw mut args_tuple_without_context);
    let mut stack_args = tuple_drop::<
        TupleInputFeedbackVectorHandleI32,
        TupleFeedbackVectorFeedbackVector<transform_view<ArgsFromToClosure<3, Construct>>>,
        4,
    >(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head_1::<ArgsFromToClosure<3, Construct>>(&raw mut stack_args);
    let vararg_stack_args = tuple_drop_1_tuple::<
        TupleFeedbackVectorFeedbackVector<transform_view<ArgsFromToClosure<3, Construct>>>,
        TupleI32IotaView<transform_view<ArgsFromToClosure<3, Construct>>>,
        transform_view<ArgsFromToClosure<3, Construct>>,
        Handle<FeedbackVector>,
    >(&raw mut stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if matches!(ConstructWithFeedbackDescriptor::STACK_ARGUMENT_ORDER, StackArgumentOrder::DEFAULT) {
        push_arguments_for_builtin::<
            TupleHandle<Handle<FeedbackVector>>,
            ConstructWithFeedbackDescriptor,
            Handle<FeedbackVector>,
            { ConstructWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, fixed_stack_args);
        push_arguments_for_builtin::<
            TupleI32IotaView<transform_view<ArgsFromToClosure<3, Construct>>>,
            ConstructWithFeedbackDescriptor,
            transform_view<ArgsFromToClosure<3, Construct>>,
            { ConstructWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
            { FIXED_INPUT_COUNT_3 },
        >(masm, vararg_stack_args);
    } else {
        push_arguments_for_builtin::<
            TupleI32IotaView<transform_view<ArgsFromToClosure<3, Construct>>>,
            ConstructWithFeedbackDescriptor,
            transform_view<ArgsFromToClosure<3, Construct>>,
            { ConstructWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
            { FIXED_INPUT_COUNT_3 },
        >(masm, vararg_stack_args);
        push_arguments_for_builtin::<
            TupleHandle<Handle<FeedbackVector>>,
            ConstructWithFeedbackDescriptor,
            Handle<FeedbackVector>,
            { ConstructWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, fixed_stack_args);
    }
    tuple_for_each_with_index_tuple_ref_3::<Input, i32, i32, MoveArgumentsForBuiltinClosureConstructWithFeedback, ()>(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosureConstructWithFeedback { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_ref<T: Copy, U: Copy, const BUILTIN: i32>(
    mut masm: *mut MaglevAssembler,
    args: *mut T,
) where
    U: NewWithU<T, *mut T> + template_utils::New<T>,
    *const U: GetOperation<*const T, T>,
    MoveArgumentsForBuiltinClosure_5<BUILTIN, *mut T>: CallRegister<T, *const T, (), 0>,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_1_2::<*mut T>::new(args);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_2::<T, U>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head::<U, T>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_ref_2::<U, MoveArgumentsForBuiltinClosure_5<BUILTIN, *mut T>, T, ()>(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosure_5::<BUILTIN, *mut T> { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_input_3<Args1: Copy, Args5: Copy, T: Copy, const BUILTIN: i32>(
    mut masm: *mut MaglevAssembler,
    args: *mut Input,
    args_2: *mut Args1,
    args_3: *mut Input,
    args_4: *mut Input,
    args_5: *mut Input,
    args_6: *mut Args5,
    args_7: *mut Handle<FeedbackVector>,
) where
    *const tuple_6<Args1, Input, Input, Input, Args5, Handle<FeedbackVector>>:
        TupleSliceImpl<Args1, Input, Input, Input, Args5>,
    *const tuple_5<Args1, Input, Input, Input, Args5>: TupleForEachWithIndexImpl<
            MoveArgumentsForBuiltinClosureInput<BUILTIN, Args1, Input, Args5, Handle<FeedbackVector>>,
            *mut MoveArgumentsForBuiltinClosureInput<BUILTIN, Args1, Input, Args5, Handle<FeedbackVector>>,
        >,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_7::<
        *mut Input,
        *mut Args1,
        *mut Input,
        *mut Input,
        *mut Input,
        *mut Args5,
        *mut Handle<FeedbackVector>,
    >::new_0(args, args_2, args_3, args_4, args_5, args_6, args_7);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        tuple_drop_1_input::<Args1, Input, Args5, Handle<FeedbackVector>>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_5::<
        tuple_6<Args1, Input, Input, Input, Args5, Handle<FeedbackVector>>,
        Args1,
        Input,
        Input,
        Input,
        Args5,
    >(&raw mut args_tuple_without_context);
    let mut stack_args = tuple_drop_5::<Args1, Args5>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    let fixed_stack_args =
        tuple_head::<TupleHandle<Handle<FeedbackVector>>, Handle<FeedbackVector>>(&raw mut stack_args);
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if matches!(STACK_ARGUMENT_ORDER, StackArgumentOrder::DEFAULT) {
        push_arguments_for_builtin::<
            TupleHandle<Handle<FeedbackVector>>,
            T,
            Handle<FeedbackVector>,
            { STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, fixed_stack_args);
    } else {
        push_arguments_for_builtin::<
            TupleHandle<Handle<FeedbackVector>>,
            T,
            Handle<FeedbackVector>,
            { STACK_ARGUMENT_ORDER as i32 },
            0,
        >(masm, fixed_stack_args);
    }
    tuple_for_each_with_index_tuple_ref_4::<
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
    args_2: *mut T,
    args_3: *mut U,
    args_4: *mut Args3,
    args_5: *mut TaggedTaggedIndex,
    args_6: *mut Handle<FeedbackVector>,
) where
    *const tuple_5<T, U, Args3, TaggedTaggedIndex, Handle<FeedbackVector>>: TupleForEachWithIndexImpl<
            MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Args1, Args2, Args3>,
            *mut MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Args1, Args2, Args3>,
        >,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple =
        tuple_6::<*mut Input, *mut T, *mut U, *mut Args3, *mut TaggedTaggedIndex, *mut Handle<FeedbackVector>>::new_0(
            args, args_2, args_3, args_4, args_5, args_6,
        );
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_1_input_2::<T, U, Args3>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_5::<
        tuple_5<T, U, Args3, TaggedTaggedIndex, Handle<FeedbackVector>>,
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
    tuple_for_each_with_index_tuple_ref_4::<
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
    args_2: *mut Register,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_2::<*mut Register, *mut Register>::new(args, args_2);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        tuple_drop::<tuple_2<*mut Register, *mut Register>, crate::src::copies::lib::tuple::TupleRegisterRegister, 0>(
            &raw mut args_tuple,
        );
    // Split args into register and stack args.
    let mut register_args = tuple_head_2::<crate::src::copies::lib::tuple::TupleRegisterRegister, Register, Register>(
        &raw mut args_tuple_without_context,
    );
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_tuple_ref::<
        crate::src::copies::lib::tuple::TupleRegisterRegister,
        MoveArgumentsForBuiltinClosure_4<BUILTIN, *mut Register, *mut Register>,
        Register,
        (),
        Register,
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
    let mut args_tuple = tuple_1_2::<*mut Input>::new_2(args);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0_2::<Input, TupleInput>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head::<TupleInput, Input>(&raw mut args_tuple_without_context);
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_input_2::<MoveArgumentsForBuiltinClosure_5<BUILTIN, Input>, T>(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosure_5::<BUILTIN, Input> { masm: &raw mut masm, _of: std::marker::PhantomData },
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_register_string_substring(
    mut masm: *mut MaglevAssembler,
    args: *mut Register,
    args_2: *mut Register,
    args_3: *mut Register,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple::<*mut Register, *mut Register, *mut Register>::with_3_t(args, args_2, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_0::<Register, Register, Register>(&raw mut args_tuple);
    // Split args into register and stack args.
    let mut register_args = tuple_head_3::<Register, Register, Register>(&raw mut args_tuple_without_context);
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
        MoveArgumentsForBuiltinClosure_2<{ builtin::StringSubstring }, *mut Register, *mut Register, *mut Register>,
        StringSubstringDescriptor,
        1,
        2,
    >(
        &raw mut register_args,
        &mut MoveArgumentsForBuiltinClosure_2::<
            { builtin::StringSubstring },
            *mut Register,
            *mut Register,
            *mut Register,
        > {
            masm: &raw mut masm,
            _of: std::marker::PhantomData,
        },
    );
    // Set the context last (to avoid clobbering).
}

impl<Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy, const BUILTIN: i32, T: Copy>
    MoveArgumentsForBuiltinNativeContextInput<
        Handle<NativeContext>,
        Args1,
        Args2,
        Args3,
        *mut Args4,
        BUILTIN,
        Args1,
        Args4,
        T,
        (),
    > for *mut MaglevAssembler
where
    *mut tuple_4<Args1, Args2, Args3, Args4>: TupleForEachWithIndexName<
            MoveArgumentsForBuiltinClosure<BUILTIN, Handle<NativeContext>, Args1, Args2, Args3, Args4>,
            T,
        >,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: *mut Handle<NativeContext>,
        args_2: *mut Args1,
        args_3: *mut Args2,
        args_4: *mut Args3,
        args_5: *mut Args4,
    ) {
        move_arguments_for_builtin_native_context::<Args1, Args2, Args3, Args4, BUILTIN, T>(
            masm, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<const BUILTIN: i32, T: Copy>
    MoveArgumentsForBuiltinWith2Args<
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
        (),
        (),
    > for *mut MaglevAssembler
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: *mut Handle<NativeContext>,
        args_2: *mut Input,
        args_3: *mut Input,
    ) {
        move_arguments_for_builtin_native_context_2::<BUILTIN, T>(masm, args, args_2, args_3)
    }
}

impl<T: Copy, const BUILTIN: i32, Args1: Copy, U: Copy, V: Copy>
    MoveArgumentsForBuiltinWithArgs<Handle<NativeContext>, T, BUILTIN, Handle<NativeContext>, Args1, U, 0, 0, V, ()>
    for *mut MaglevAssembler
where
    U: NewWithU<T, *mut T> + template_utils::New<T>,
    *const U: GetOperation<*const T, T>,
    *mut U: TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosure_4<BUILTIN, Handle<NativeContext>, Args1>, V>,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: *mut Handle<NativeContext>, args_2: *mut T) {
        move_arguments_for_builtin_native_context_3::<T, U, BUILTIN, Args1, V>(masm, args, args_2)
    }
}

impl<T: Copy, U: Copy, const BUILTIN: i32, Args1: Copy, V: Copy>
    MoveArgumentsForBuiltinNativeContext<Handle<NativeContext>, T, i32, Handle<U>, BUILTIN, Args1, V>
    for *mut MaglevAssembler
where
    *mut tuple<T, i32, Handle<U>>: TupleForEachWithIndex<
            MoveArgumentsForBuiltinClosure_3<BUILTIN, Handle<NativeContext>, Args1, i32, Handle<U>>,
            V,
        >,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: *mut Handle<NativeContext>,
        args_2: *mut T,
        args_3: *mut i32,
        args_4: *mut Handle<U>,
    ) {
        move_arguments_for_builtin_maglev_assembler_native_context::<T, U, BUILTIN, Args1, V>(
            masm, args, args_2, args_3, args_4,
        )
    }
}

impl<Args1: Copy, Args2: Copy, Args3: Copy, const BUILTIN: i32, T: Copy>
    MoveArgumentsForBuiltinNativeContext<Input, Args1, Args2, Args3, BUILTIN, Args1, T> for *mut MaglevAssembler
where
    *mut tuple<Args1, Args2, Args3>:
        TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_3<BUILTIN, Input, Args1, Args2, Args3>, T>,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: *mut Input,
        args_2: *mut Args1,
        args_3: *mut Args2,
        args_4: *mut Args3,
    ) {
        move_arguments_for_builtin_maglev_assembler_input::<Args1, Args2, Args3, BUILTIN, T>(
            masm, args, args_2, args_3, args_4,
        )
    }
}

impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy, const M: usize, const K: usize, X: Copy, Y: Copy, Z: Copy>
    MoveArgumentsForBuiltinWith2Args<Input, T, U, N, Input, T, V, W, M, K, X, Y, Z> for *mut MaglevAssembler
where
    *mut tuple<*mut Input, *mut T, *mut U>: TupleDrop<W, M>,
    *mut W: TupleHead<W, K, X, Y> + TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<N, Input, T, V>, Z>,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: *mut Input, args_2: *mut T, args_3: *mut U) {
        move_arguments_for_builtin::<Input, T, U, W, M, K, X, Y, N, Input, T, V, Z>(masm, args, args_2, args_3)
    }
}

rt::forward!(*mut MaglevAssembler as MoveArgumentsForBuiltinWith2Args<Register, Register, i32, { builtin::DetachContextCell }, *mut Register, *mut Register, i32, (), 0, 0, (), (), ()>: move_arguments_for_builtin(masm: Self, args: *mut Register, args_2: *mut Register, args_3: *mut i32) = move_arguments_for_builtin::<Register, Register, i32, tuple<Register, Register, i32>, 0, 3, (), (), { builtin::DetachContextCell }, *mut Register, *mut Register, i32, DetachContextCellDescriptor>);

impl<const N: i32, T: Copy>
    MoveArgumentsForBuiltinWith2Args<Register, i32, Register, N, Register, i32, *mut Register, T, 0, 0, (), (), ()>
    for *mut MaglevAssembler
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: *mut Register, args_2: *mut i32, args_3: *mut Register) {
        move_arguments_for_builtin::<
            Register,
            i32,
            Register,
            tuple<Register, i32, Register>,
            0,
            3,
            (),
            (),
            N,
            Register,
            i32,
            *mut Register,
            T,
        >(masm, args, args_2, args_3)
    }
}

rt::forward!(*mut MaglevAssembler as MoveArgumentsForBuiltinNativeContextInput<Input, Input, i32, Input, *mut transform_view<CallWithSpreadArgsNoSpreadClosure>, { builtin::CallWithSpread }, Input, transform_view<CallWithSpreadArgsNoSpreadClosure>, (), ()>: move_arguments_for_builtin(masm: Self, args: *mut Input, args_2: *mut Input, args_3: *mut i32, args_4: *mut Input, args_5: *mut transform_view<CallWithSpreadArgsNoSpreadClosure>) = move_arguments_for_builtin_i32_iota_view);

impl<Args1: Copy, const BUILTIN: i32, T: Copy, const N: usize, const M: usize, U: Copy, V: Copy>
    MoveArgumentsForBuiltinWithArgs<Input, Args1, BUILTIN, Input, Args1, T, N, M, U, V> for *mut MaglevAssembler
where
    *mut tuple_2<*mut Input, *mut Args1>: TupleDrop<T, N>,
    *mut T:
        TupleHead<T, M, Input, U> + TupleForEachWithIndex_2<MoveArgumentsForBuiltinClosure_4<BUILTIN, Input, Args1>, V>,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: *mut Input, args_2: *mut Args1) {
        move_arguments_for_builtin_move::<Args1, T, N, M, U, BUILTIN, V>(masm, args, args_2)
    }
}

impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy>
    MoveArgumentsForBuiltinNativeContextInput<Input, Input, Input, i32, T, N, Input, U, V, W> for *mut MaglevAssembler
where
    *const tuple_5<*mut Input, *mut Input, *mut Input, *mut i32, T>:
        TupleSliceImplNativeContext_2<Input, Input, i32, V>,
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
        args_2: *mut Input,
        args_3: *mut Input,
        args_4: *mut i32,
        args_5: T,
    ) {
        move_arguments_for_builtin_input_2::<Input, Input, i32, T, V, N, Input, U, W>(
            masm, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy, U: Copy, const N: i32, V: Copy>
    MoveArgumentsForBuiltinNativeContextInput<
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
    *mut tuple_4<T, U, TaggedTaggedIndex, Handle<FeedbackVector>>: TupleForEachWithIndexName<
            MoveArgumentsForBuiltinClosure<N, Input, V, U, TaggedTaggedIndex, Handle<FeedbackVector>>,
            (),
        >,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: *mut Input,
        args_2: *mut T,
        args_3: *mut U,
        args_4: *mut TaggedTaggedIndex,
        args_5: *mut Handle<FeedbackVector>,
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
        >(masm, args, args_2, args_3, args_4, args_5)
    }
}

rt::forward!(*mut MaglevAssembler as MoveArgumentsForBuiltinWith6Args<Input, i32, Handle<FeedbackVector>, transform_view<ArgsFromToClosure<3, Construct>>, { builtin::Construct_WithFeedback }, ()>: move_arguments_for_builtin(masm: Self, args: *mut Input, args_2: *mut Input, args_3: *mut Input, args_4: *mut i32, args_5: *mut i32, args_6: *mut Handle<FeedbackVector>, args_7: *mut transform_view<ArgsFromToClosure<3, Construct>>) = move_arguments_for_builtin_i32);

impl<T: Copy, const BUILTIN: i32, U: Copy> MoveArgumentsForBuiltin<T, BUILTIN, *mut T, U> for *mut MaglevAssembler
where
    U: NewWithU<T, *mut T> + template_utils::New<T>,
    *const U: GetOperation<*const T, T>,
    MoveArgumentsForBuiltinClosure_5<BUILTIN, *mut T>: CallRegister<T, *const T, (), 0>,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: *mut T) {
        move_arguments_for_builtin_ref::<T, U, BUILTIN>(masm, args)
    }
}

impl<Args1: Copy, Args5: Copy, const BUILTIN: i32, T: Copy>
    MoveArgumentsForBuiltinWith6Args<Args1, Input, Args5, Handle<FeedbackVector>, BUILTIN, T> for *mut MaglevAssembler
where
    *const tuple_6<Args1, Input, Input, Input, Args5, Handle<FeedbackVector>>:
        TupleSliceImpl<Args1, Input, Input, Input, Args5>,
    *const tuple_5<Args1, Input, Input, Input, Args5>: TupleForEachWithIndexImpl<
            MoveArgumentsForBuiltinClosureInput<BUILTIN, Args1, Input, Args5, Handle<FeedbackVector>>,
            *mut MoveArgumentsForBuiltinClosureInput<BUILTIN, Args1, Input, Args5, Handle<FeedbackVector>>,
        >,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: *mut Input,
        args_2: *mut Args1,
        args_3: *mut Input,
        args_4: *mut Input,
        args_5: *mut Input,
        args_6: *mut Args5,
        args_7: *mut Handle<FeedbackVector>,
    ) {
        move_arguments_for_builtin_input_3::<Args1, Args5, T, BUILTIN>(
            masm, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl<const BUILTIN: i32>
    MoveArgumentsForBuiltinWithArgs<Register, Register, BUILTIN, *mut Register, *mut Register, (), 0, 0, (), ()>
    for *mut MaglevAssembler
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: *mut Register, args_2: *mut Register) {
        move_arguments_for_builtin_register::<BUILTIN>(masm, args, args_2)
    }
}

impl<const BUILTIN: i32, T: Copy> MoveArgumentsForBuiltin<Input, BUILTIN, Input, T> for *mut MaglevAssembler {
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: *mut Input) {
        move_arguments_for_builtin_input::<BUILTIN, T>(masm, args)
    }
}

rt::forward!(*mut MaglevAssembler as MoveArgumentsForBuiltinWith2Args<Register, Register, Register, { builtin::StringSubstring }, *mut Register, *mut Register, *mut Register, (), 0, 0, (), (), ()>: move_arguments_for_builtin(masm: Self, args: *mut Register, args_2: *mut Register, args_3: *mut Register) = move_arguments_for_builtin_register_string_substring);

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
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter_i32_4(index.to_usize::<N>() as i32);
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
        let target = StaticCallInterfaceDescriptor::<V>::get_register_parameter_i32_4(index.to_usize::<N>() as i32);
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

impl MoveArgumentsForBuiltinClosure_4<{ builtin::ToNumber }, Handle<NativeContext>, *mut Register> {
    #[inline]
    pub unsafe fn call_to_number(this: *const Self, arg: Register, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<TypeConversionDescriptor>::get_register_parameter_i32_6(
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

impl MoveArgumentsForBuiltinClosure_5<{ builtin::CopyFastSmiOrObjectElements }, *mut Register> {
    #[inline]
    pub unsafe fn call(this: *const Self, arg: Register, index: integral_constant<usize>) {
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
        let target = StaticCallInterfaceDescriptor::<GrowArrayElementsDescriptor>::get_register_parameter_i32_3(
            index.to_usize::<N>() as i32,
        );
        MaglevAssembler::move_register_register(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltinClosure_5<{ builtin::NewHeapNumber }, *mut XMMRegister> {
    #[inline]
    pub unsafe fn call(this: *const Self, arg: XMMRegister, index: integral_constant<usize>) {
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
    pub unsafe fn call_i32(this: *const Self, arg: i32, index: integral_constant<usize>) {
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
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter_i32_2(index.to_usize::<N>() as i32);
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
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter_i32_2(index.to_usize::<N>() as i32);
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
        StaticCallInterfaceDescriptor::<T>::get_register_parameter_i32_2(index.to_usize::<N>() as i32);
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
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter_i32(index.to_usize::<N>() as i32);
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
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter_i32(index.to_usize::<N>() as i32);
        <MaglevAssembler as Move<Register, T>>::move_(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32> MoveArgumentsForBuiltinClosure_3<BUILTIN, Input, Input, i32, i32> {
    #[inline]
    pub unsafe fn call_input_2(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<CallForwardVarargsDescriptor>::get_register_parameter_i32_4(
            index.to_usize::<0>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltinClosureCallWithSpread {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, arg: i32, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<CallWithSpreadDescriptor>::get_register_parameter_i32_4(
            index.to_usize::<1>() as i32,
        );
        MaglevAssembler::move_register_i32(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_input_3<const N: usize>(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<CallWithSpreadDescriptor>::get_register_parameter_i32_4(
            index.to_usize::<N>() as i32
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32> MoveArgumentsForBuiltinClosure_2<BUILTIN, Input, Input, *mut u32> {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, arg: u32, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<CallTrampolineDescriptor>::get_register_parameter_i32_3(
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
        StaticCallInterfaceDescriptor::<T>::get_register_parameter_i32_3(index.to_usize::<N>() as i32);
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
        StaticCallInterfaceDescriptor::<T>::get_register_parameter_i32(index.to_usize::<N>() as i32);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltinClosureConstructWithFeedback {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, arg: i32, index: integral_constant<usize>) {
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
    pub unsafe fn call_tagged_index(this: *const Self, arg: TaggedTaggedIndex, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        let target = StaticCallInterfaceDescriptor::<DefineKeyedOwnWithVectorDescriptor>::get_register_parameter_i32(
            index.to_usize::<4>() as i32,
        );
        MaglevAssembler::move_register_tagged_index(*(*this).masm, target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        StaticCallInterfaceDescriptor::<DefineKeyedOwnWithVectorDescriptor>::get_register_parameter_i32(
            index.to_usize::<N>() as i32,
        );
        // TODO(leszeks): Support iterator range for register args.
    }
}

pub type MoveArgumentsForBuiltinClosureLoadSuperICRegister =
    MoveArgumentsForBuiltinClosureTaggedIndex<{ builtin::LoadSuperIC }, *mut Register, *mut Register, Handle<Name>>;

pub type MoveArgumentsForBuiltinClosureLoadICRegister = MoveArgumentsForBuiltinClosure<
    { builtin::LoadIC },
    Input,
    *mut Register,
    Handle<Name>,
    TaggedTaggedIndex,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureStoreIC =
    MoveArgumentsForBuiltinClosureTaggedIndex<{ builtin::StoreIC }, Input, Handle<Name>, Input>;

pub type MoveArgumentsForBuiltinClosureBigIntBitwiseXorNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntBitwiseXorNoThrow }, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureBigIntBitwiseOrNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntBitwiseOrNoThrow }, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureIncrementWithFeedback = MoveArgumentsForBuiltinClosure_3<
    { builtin::Increment_WithFeedback },
    Handle<NativeContext>,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureKeyedLoadIC = MoveArgumentsForBuiltinClosure<
    { builtin::KeyedLoadIC },
    Input,
    Input,
    Input,
    TaggedTaggedIndex,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureDivideWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::Divide_WithFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureFastNewClosure = MoveArgumentsForBuiltinClosure_2<
    { builtin::FastNewClosure },
    Input,
    Handle<SharedFunctionInfo>,
    Handle<FeedbackCell>,
>;

pub type MoveArgumentsForBuiltinClosureGreaterThanWithEmbeddedFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::GreaterThan_WithEmbeddedFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureFastNewFunctionContextEval =
    MoveArgumentsForBuiltinClosure_2<{ builtin::FastNewFunctionContextEval }, Input, Handle<ScopeInfo>, u32>;

pub type MoveArgumentsForBuiltinClosureExponentiateWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::Exponentiate_WithFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureLoadICInput = MoveArgumentsForBuiltinClosure<
    { builtin::LoadIC },
    Input,
    Input,
    Handle<Name>,
    TaggedTaggedIndex,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureBigIntBitwiseAndNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntBitwiseAndNoThrow }, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureLoadSuperICInput =
    MoveArgumentsForBuiltinClosureTaggedIndex<{ builtin::LoadSuperIC }, Input, Input, Handle<Name>>;

pub type MoveArgumentsForBuiltinClosureModulusWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::Modulus_WithFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureFastNewFunctionContextFunction =
    MoveArgumentsForBuiltinClosure_2<{ builtin::FastNewFunctionContextFunction }, Input, Handle<ScopeInfo>, u32>;

pub type MoveArgumentsForBuiltinClosureLoadGlobalIC = MoveArgumentsForBuiltinClosure_3<
    { builtin::LoadGlobalIC },
    Input,
    Handle<Name>,
    TaggedTaggedIndex,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureBigIntEqual =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntEqual }, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureCallForwardVarargs =
    MoveArgumentsForBuiltinClosure_3<{ builtin::CallForwardVarargs }, Input, Input, i32, i32>;

pub type MoveArgumentsForBuiltinClosureGetTemplateObject = MoveArgumentsForBuiltinClosure<
    { builtin::GetTemplateObject },
    Handle<NativeContext>,
    Handle<SharedFunctionInfo>,
    Input,
    i32,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureShiftRightWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::ShiftRight_WithFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureCallApiCallbackOptimized = MoveArgumentsForBuiltinClosure_3<
    { builtin::CallApiCallbackOptimized },
    Handle<NativeContext>,
    *mut ExternalReference,
    i32,
    Handle<FunctionTemplateInfo>,
>;

pub type MoveArgumentsForBuiltinClosureMultiplyWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::Multiply_WithFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureDeleteProperty =
    MoveArgumentsForBuiltinClosure_3<{ builtin::DeleteProperty }, Input, Input, Input, TaggedSmi>;

pub type MoveArgumentsForBuiltinClosureBigIntShiftRightNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntShiftRightNoThrow }, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureDecrementWithFeedback = MoveArgumentsForBuiltinClosure_3<
    { builtin::Decrement_WithFeedback },
    Handle<NativeContext>,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureBigIntLessThanOrEqual =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntLessThanOrEqual }, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureCreateShallowObjectLiteral = MoveArgumentsForBuiltinClosure<
    { builtin::CreateShallowObjectLiteral },
    Handle<NativeContext>,
    Handle<FeedbackVector>,
    TaggedTaggedIndex,
    Handle<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type MoveArgumentsForBuiltinClosureBigIntMultiplyNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntMultiplyNoThrow }, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureStrictEqualWithEmbeddedFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::StrictEqual_WithEmbeddedFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureInstanceOfWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::InstanceOf_WithFeedback },
    Input,
    Input,
    Input,
    i32,
    *const Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureBigIntModulusNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntModulusNoThrow }, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureGreaterThanOrEqualWithEmbeddedFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::GreaterThanOrEqual_WithEmbeddedFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureForInNext =
    MoveArgumentsForBuiltinClosureInput<{ builtin::ForInNext }, i32, Input, Input, Handle<FeedbackVector>>;

pub type MoveArgumentsForBuiltinClosureCreateShallowArrayLiteral = MoveArgumentsForBuiltinClosure<
    { builtin::CreateShallowArrayLiteral },
    Handle<NativeContext>,
    Handle<FeedbackVector>,
    TaggedTaggedIndex,
    Handle<HeapObject>,
    TaggedSmi,
>;

pub type MoveArgumentsForBuiltinClosureSubtractWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::Subtract_WithFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureDefineKeyedOwnIC = MoveArgumentsForBuiltinClosureInput<
    { builtin::DefineKeyedOwnIC },
    Input,
    Input,
    TaggedTaggedIndex,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureStringAddNoMapCheck =
    MoveArgumentsForBuiltinClosure_2<{ builtin::StringAdd_NoMapCheck }, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureConstructWithFeedback = MoveArgumentsForBuiltinClosureInput<
    { builtin::Construct_WithFeedback },
    Input,
    i32,
    Handle<FeedbackVector>,
    transform_view<ArgsFromToClosure<3, Construct>>,
>;

pub type MoveArgumentsForBuiltinClosureLoadGlobalICInsideTypeof = MoveArgumentsForBuiltinClosure_3<
    { builtin::LoadGlobalICInsideTypeof },
    Input,
    Handle<Name>,
    TaggedTaggedIndex,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureBitwiseNotWithFeedback = MoveArgumentsForBuiltinClosure_3<
    { builtin::BitwiseNot_WithFeedback },
    Handle<NativeContext>,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureCallWithSpread = MoveArgumentsForBuiltinClosure<
    { builtin::CallWithSpread },
    Input,
    Input,
    i32,
    Input,
    transform_view<CallWithSpreadArgsNoSpreadClosure>,
>;

pub type MoveArgumentsForBuiltinClosureForInPrepare = MoveArgumentsForBuiltinClosure_3<
    { builtin::ForInPrepare },
    Input,
    Input,
    TaggedTaggedIndex,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureCallApiCallbackOptimizedNoProfiling = MoveArgumentsForBuiltinClosure_3<
    { builtin::CallApiCallbackOptimizedNoProfiling },
    Handle<NativeContext>,
    *mut ExternalReference,
    i32,
    Handle<FunctionTemplateInfo>,
>;

pub type MoveArgumentsForBuiltinClosureDefineNamedOwnIC =
    MoveArgumentsForBuiltinClosureTaggedIndex<{ builtin::DefineNamedOwnIC }, Input, Handle<Name>, Input>;

pub type MoveArgumentsForBuiltinClosureCreateRegExpLiteral = MoveArgumentsForBuiltinClosure<
    { builtin::CreateRegExpLiteral },
    Handle<NativeContext>,
    Handle<FeedbackVector>,
    TaggedTaggedIndex,
    Handle<String>,
    TaggedSmi,
>;

pub type MoveArgumentsForBuiltinClosureStoreGlobalIC = MoveArgumentsForBuiltinClosure<
    { builtin::StoreGlobalIC },
    Input,
    Handle<Name>,
    Input,
    TaggedTaggedIndex,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureLessThanOrEqualWithEmbeddedFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::LessThanOrEqual_WithEmbeddedFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureConstructFunctionForwardVarargs =
    MoveArgumentsForBuiltinClosure<{ builtin::ConstructFunctionForwardVarargs }, Input, Input, Input, i32, i32>;

pub type MoveArgumentsForBuiltinClosureBigIntShiftLeftNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntShiftLeftNoThrow }, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureGetIteratorWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::GetIteratorWithFeedback },
    Input,
    Input,
    TaggedTaggedIndex,
    TaggedTaggedIndex,
    Handle<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureBigIntDivideNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntDivideNoThrow }, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureEqualWithEmbeddedFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::Equal_WithEmbeddedFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureNegateWithFeedback = MoveArgumentsForBuiltinClosure_3<
    { builtin::Negate_WithFeedback },
    Handle<NativeContext>,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureCreateObjectFromSlowBoilerplate = MoveArgumentsForBuiltinClosure<
    { builtin::CreateObjectFromSlowBoilerplate },
    Handle<NativeContext>,
    Handle<FeedbackVector>,
    TaggedTaggedIndex,
    Handle<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type MoveArgumentsForBuiltinClosureBigIntSubtractNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntSubtractNoThrow }, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureBigIntAddNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntAddNoThrow }, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureBitwiseXorWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::BitwiseXor_WithFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureConstructForwardVarargs =
    MoveArgumentsForBuiltinClosure<{ builtin::ConstructForwardVarargs }, Input, Input, Input, i32, i32>;

pub type MoveArgumentsForBuiltinClosureBigIntLessThan =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntLessThan }, Handle<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureShiftRightLogicalWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::ShiftRightLogical_WithFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureLessThanWithEmbeddedFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::LessThan_WithEmbeddedFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureAddWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::Add_WithFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureShiftLeftWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::ShiftLeft_WithFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureCreateArrayFromSlowBoilerplate = MoveArgumentsForBuiltinClosure<
    { builtin::CreateArrayFromSlowBoilerplate },
    Handle<NativeContext>,
    Handle<FeedbackVector>,
    TaggedTaggedIndex,
    Handle<HeapObject>,
    TaggedSmi,
>;

pub type MoveArgumentsForBuiltinClosureStringFastLocaleCompare = MoveArgumentsForBuiltinClosure<
    { builtin::StringFastLocaleCompare },
    Handle<NativeContext>,
    Input,
    Input,
    Input,
    Input,
>;

pub type MoveArgumentsForBuiltinClosureCallFunctionForwardVarargs =
    MoveArgumentsForBuiltinClosure_3<{ builtin::CallFunctionForwardVarargs }, Input, Input, i32, i32>;

pub type MoveArgumentsForBuiltinClosureBitwiseOrWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::BitwiseOr_WithFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureStringEqual =
    MoveArgumentsForBuiltinClosure_2<{ builtin::StringEqual }, Input, Handle<InternalizedString>, *mut Register>;

pub type MoveArgumentsForBuiltinClosureBitwiseAndWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::BitwiseAnd_WithFeedback },
    Handle<NativeContext>,
    Input,
    Input,
    i32,
    Handle<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureDefineNamedOwnInLiteralIC =
    MoveArgumentsForBuiltinClosureTaggedIndex<{ builtin::DefineNamedOwnInLiteralIC }, Input, Handle<Name>, Input>;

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

impl<T: Copy, const BUILTIN: i32, Args0: Copy, Args1: Copy, U: Copy, const N: usize> CallRegister<T, *const T, U, N>
    for MoveArgumentsForBuiltinClosure_4<BUILTIN, Args0, Args1>
where
    MaglevAssembler: Move<Register, T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: T, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_4::<BUILTIN, Args0, Args1>::call_2::<T, U, N>(this, arg, index)
    }
}

impl<const BUILTIN: i32, Args0: Copy, Args1: Copy, T: Copy> CallInput_3<T>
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

rt::forward!(MoveArgumentsForBuiltinClosureForInPrepare as Call<TaggedTaggedIndex, *const TaggedTaggedIndex, (), 0>: call(this: *const Self, arg: TaggedTaggedIndex, index: integral_constant<usize>) = Self::call_2::<TaggedTaggedIndex, ForInPrepareDescriptor, 1>);
rt::forward!(MoveArgumentsForBuiltinClosureDeleteProperty as Call<TaggedSmi, *const TaggedSmi, (), 0>: call(this: *const Self, arg: TaggedSmi, index: integral_constant<usize>) = Self::call_2::<TaggedSmi, DeletePropertyDescriptor, 2>);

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

impl<const BUILTIN: i32, Args0: Copy, Args2: Copy, Args3: Copy, T: Copy, const N: usize> CallInput<T, N>
    for MoveArgumentsForBuiltinClosure_3<BUILTIN, Args0, Input, Args2, Args3>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: *const Input, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_3::<BUILTIN, Args0, Input, Args2, Args3>::call_input::<T, N>(this, arg, index)
    }
}

impl<const BUILTIN: i32, Args0: Copy, Args1: Copy, Args2: Copy, T: Copy, const N: usize> CallInput<T, N>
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

rt::forward!(MoveArgumentsForBuiltinClosure_5<{ builtin::CopyFastSmiOrObjectElements }, *mut Register> as CallRegister<Register, *const Register, (), 0>: call(this: *const Self, arg: Register, index: integral_constant<usize>) = MoveArgumentsForBuiltinClosure_5::<{ builtin::CopyFastSmiOrObjectElements }, *mut Register>::call);

impl<const BUILTIN: i32, const N: usize> Call<Register, *const Register, (), N>
    for MoveArgumentsForBuiltinClosure_4<BUILTIN, *mut Register, *mut Register>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: Register, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_4::<BUILTIN, *mut Register, *mut Register>::call_register::<N>(this, arg, index)
    }
}

rt::forward!(MoveArgumentsForBuiltinClosure_5<{ builtin::NewHeapNumber }, *mut XMMRegister> as CallRegister<XMMRegister, *const XMMRegister, (), 0>: call(this: *const Self, arg: XMMRegister, index: integral_constant<usize>) = MoveArgumentsForBuiltinClosure_5::<{ builtin::NewHeapNumber }, *mut XMMRegister>::call);

impl<const BUILTIN: i32, T: Copy> CallInput_3<T> for MoveArgumentsForBuiltinClosure_5<BUILTIN, Input> {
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
    CallTaggedIndex<T, *const T, U, N> for MoveArgumentsForBuiltinClosure<BUILTIN, Input, Args1, Args2, Args3, Args4>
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

impl<const BUILTIN: i32, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy, T: Copy, const N: usize> CallInput_2<T, N>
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

impl<const N: usize> CallTaggedIndex<i32, *const i32, (), N> for MoveArgumentsForBuiltinClosureConstructWithFeedback {
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: i32, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosureConstructWithFeedback::call::<N>(this, arg, index)
    }
}

impl<const N: usize> CallInput_2<(), N> for MoveArgumentsForBuiltinClosureConstructWithFeedback {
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
}

pub trait MoveArgumentsForBuiltinNativeContextInput<Args0, T, Args2, Args3, U, const BUILTIN: i32, Args1, Args4, V, W>:
    Sized
{
    unsafe fn move_arguments_for_builtin(
        masm: *mut MaglevAssembler,
        args: *mut Args0,
        args_2: *mut T,
        args_3: *mut Args2,
        args_4: *mut Args3,
        args_5: U,
    );
}

pub trait MoveArgumentsForBuiltinWith2Args<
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
    Y,
    Z,
>: Sized
{
    unsafe fn move_arguments_for_builtin(masm: *mut MaglevAssembler, args: *mut T, args_2: *mut U, args_3: *mut V);
}

pub trait MoveArgumentsForBuiltinWithArgs<
    T,
    U,
    const BUILTIN: i32,
    Args0,
    Args1,
    V,
    const N: usize,
    const M: usize,
    W,
    X,
>: Sized
{
    unsafe fn move_arguments_for_builtin(masm: *mut MaglevAssembler, args: *mut T, args_2: *mut U);
}

pub trait MoveArgumentsForBuiltinNativeContext<Args0, T, Args2, Args3, const BUILTIN: i32, Args1, U>: Sized {
    unsafe fn move_arguments_for_builtin(
        masm: *mut MaglevAssembler,
        args: *mut Args0,
        args_2: *mut T,
        args_3: *mut Args2,
        args_4: *mut Args3,
    );
}

pub trait MoveArgumentsForBuiltinWith6Args<Args1, Args3, Args5, Args6, const BUILTIN: i32, T>: Sized {
    unsafe fn move_arguments_for_builtin(
        masm: *mut MaglevAssembler,
        args: *mut Input,
        args_2: *mut Args1,
        args_3: *mut Input,
        args_4: *mut Args3,
        args_5: *mut Args3,
        args_6: *mut Args5,
        args_7: *mut Args6,
    );
}

pub trait MoveArgumentsForBuiltin<T, const BUILTIN: i32, Args0, U>: Sized {
    unsafe fn move_arguments_for_builtin(masm: *mut MaglevAssembler, args: *mut T);
}

impl MaglevAssembler {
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
        Self::call_builtin(this, builtin::ConstructWithSpread_WithFeedback);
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
        Self::compare_int32_and_jump_if_i32(
            this,
            src,
            Smi::MAX_VALUE,
            Condition::UNSIGNED_GREATER_THAN,
            fail,
            distance,
        );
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
                Condition::UNSIGNED_LESS_THAN_EQUAL,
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
        Self::compare_int_ptr_and_jump_if_i32(this, obj, smi_max_value_int32, Condition::GREATER_THAN, fail, distance);
        Self::compare_int_ptr_and_jump_if_i32(this, obj, smi_min_value_int32, Condition::LESS_THAN, fail, distance);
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
            if jump_if_true { Condition::UNSIGNED_LESS_THAN_EQUAL } else { Condition::UNSIGNED_GREATER_THAN },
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
        let info = NodeBase::exception_handler_info_mut(node);
        if !ExceptionHandlerInfo::has_exception_handler(info) {
            return;
        }
        ExceptionHandlerInfo::set_pc_offset(info, AssemblerBase::pc_offset_for_safepoint(this as *const AssemblerBase));
        MaglevCodeGenState::push_handler_info(Self::code_gen_state(this), node);
    }

    #[inline]
    pub unsafe fn define_exception_handler_and_lazy_deopt_point(this: *mut Self, node: *mut NodeBase) {
        Self::define_exception_handler_point(this, node);
        Self::define_lazy_deopt_point(this, NodeBase::lazy_deopt_info_mut(node));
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
            BitField::<bool, 1, 1, u8>::MASK_BOOL,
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
            BitField::<bool, 1, 1, u8>::MASK_BOOL,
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
            BitField::<bool, 0, 1, u8>::MASK_BOOL,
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
            usize,
            u8,
            u8,
            RegisterSnapshot,
            ZoneLabelRef,
            Register,
            Register,
            *mut RegisterSnapshot,
            Register,
            Register,
            *mut RegisterSnapshot,
        >(
            this,
            Condition::NOT_EQUAL,
            Some(|masm: *mut Self, done: usize, object: u8, result_reg: u8, mut snapshot: RegisterSnapshot| {
                let mut done: ZoneLabelRef = rt::same_bytes(done);
                let mut object: Register = rt::same_bytes(object);
                let result_reg: Register = rt::same_bytes(result_reg);
                {
                    RegListBase::<Register>::clear(&raw mut snapshot.live_registers, result_reg);
                    RegListBase::<Register>::clear(&raw mut snapshot.live_tagged_registers, result_reg);
                    rt::scoped!(
                        SaveRegisterStateForCall,
                        save_register_state = SaveRegisterStateForCall::new(masm, snapshot)
                    );
                    Self::call_builtin_args_3::<
                        Register,
                        { builtin::CopyFastSmiOrObjectElements },
                        *mut Register,
                        TupleRegister,
                    >(masm, &raw mut object);
                    SaveRegisterStateForCall::define_safepoint(&raw mut save_register_state);
                    Self::move_register_register(masm, result_reg, RETURN_REGISTER0);
                }
                Self::jump(masm, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
            }),
            &raw mut done,
            &raw mut object,
            &raw mut elements,
            &raw mut register_snapshot,
        );
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::deref(&raw mut done));
    }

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
                    string_view::of(c"-- Jump to deferred code"),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_66_VALUE.p() }),
                );
            }
            Self::jump_if_smi(
                this,
                value,
                Self::make_deferred_code_4::<
                    u8,
                    usize,
                    usize,
                    Register,
                    ZoneLabelRef,
                    ZoneLabelRef,
                    Register,
                    *mut ZoneLabelRef,
                >(
                    this,
                    Some(|masm: *mut Self, value: u8, is_true: usize, is_false: usize| {
                        let mut value: Register = rt::same_bytes(value);
                        let mut is_true: ZoneLabelRef = rt::same_bytes(is_true);
                        let mut is_false: ZoneLabelRef = rt::same_bytes(is_false);
                        // Check if {value} is not zero.
                        Self::compare_smi_and_jump_if(
                            masm,
                            value,
                            Smi::from_int(0),
                            Condition::EQUAL,
                            ZoneLabelRef::deref(&raw mut is_false),
                            LabelDistance::Far,
                        );
                        Self::jump(masm, ZoneLabelRef::deref(&raw mut is_true), LabelDistance::Far);
                    }),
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
            Condition::UNSIGNED_LESS_THAN,
            ZoneLabelRef::deref(&raw mut is_false),
            LabelDistance::Far,
        );
        // Reuse the condition flags from the above int32 compare to also check for
        // the true value itself.
        Self::jump_if(this, Condition::EQUAL, ZoneLabelRef::deref(&raw mut is_true), LabelDistance::Far);
        let mut map = TemporaryRegisterScope::acquire_scratch(temps);
        MacroAssembler::load_map(this as *mut MacroAssembler, map, value);
        if !CompilationDependencies::depend_on_no_undetectable_objects_protector(JSHeapBroker::dependencies(
            MaglevCompilationInfo::broker(Self::compilation_info(this)),
        )) {
            // Check if {{value}} is undetectable.
            Self::test_uint8_and_jump_if_any_set(
                this,
                field_mem_operand(map, offset_of!(Map, bit_field) as i32),
                BitField::<bool, 1, 1, u8>::MASK_BOOL,
                ZoneLabelRef::deref(&raw mut is_false),
                LabelDistance::Far,
            );
        }
        // Check if {{value}} is a HeapNumber.
        Self::jump_if_root(
            this,
            map,
            RootIndex::HeapNumberMap,
            Self::make_deferred_code_4::<
                u8,
                usize,
                usize,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
                Register,
                *mut ZoneLabelRef,
            >(
                this,
                Some(|masm: *mut Self, value: u8, is_true: usize, is_false: usize| {
                    let mut value: Register = rt::same_bytes(value);
                    let mut is_true: ZoneLabelRef = rt::same_bytes(is_true);
                    let mut is_false: ZoneLabelRef = rt::same_bytes(is_false);
                    Self::compare_double_and_jump_if_zero_or_nan(
                        masm,
                        field_mem_operand(value, offset_of!(HeapNumber, value) as i32),
                        ZoneLabelRef::deref(&raw mut is_false),
                        LabelDistance::Far,
                    );
                    Self::jump(masm, ZoneLabelRef::deref(&raw mut is_true), LabelDistance::Far);
                }),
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
            Self::make_deferred_code::<
                u8,
                u8,
                usize,
                usize,
                Register,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
            >(
                this,
                Some(|masm: *mut Self, value: u8, map: u8, is_true: usize, is_false: usize| {
                    let mut value: Register = rt::same_bytes(value);
                    let mut map: Register = rt::same_bytes(map);
                    let mut is_true: ZoneLabelRef = rt::same_bytes(is_true);
                    let mut is_false: ZoneLabelRef = rt::same_bytes(is_false);
                    rt::object!(temps = TemporaryRegisterScope::construct(masm));
                    TemporaryRegisterScope::include_scratch(temps, map);
                    Self::test_int32_and_jump_if_all_clear_operand(
                        masm,
                        field_mem_operand(value, offset_of!(BigInt, base.bitfield) as i32),
                        BIT_FIELD_MASK_8 as i32,
                        ZoneLabelRef::deref(&raw mut is_false),
                        LabelDistance::Far,
                    );
                    Self::jump(masm, ZoneLabelRef::deref(&raw mut is_true), LabelDistance::Far);
                }),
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
                let int_value = Int32Constant::value(NodeBase::cast_mut::<Int32Constant>(&raw mut (*value).base.base));
                if Smi::is_valid::<i32>(int_value) {
                    Self::move_register_smi(this, dst, Smi::from_int(int_value));
                } else {
                    Self::move_heap_number(this, dst, int_value as f64);
                }
                return;
            }
            Opcode::IntPtrConstant => {
                let intptr_value =
                    IntPtrConstant::value(NodeBase::cast_mut::<IntPtrConstant>(&raw mut (*value).base.base));
                if intptr_value <= i32::MAX as isize && Smi::is_valid::<i32>(intptr_value as i32) {
                    Self::move_register_smi(this, dst, Smi::from_int(intptr_value as i32));
                } else {
                    Self::move_heap_number(this, dst, intptr_value as f64);
                }
                return;
            }
            Opcode::Uint32Constant => {
                let uint_value =
                    Uint32Constant::value(NodeBase::cast_mut::<Uint32Constant>(&raw mut (*value).base.base));
                if Smi::is_valid_u32(uint_value) {
                    Self::move_register_smi(this, dst, Smi::from_int(uint_value as i32));
                } else {
                    Self::move_heap_number(this, dst, uint_value as f64);
                }
                return;
            }
            Opcode::Float64Constant => {
                let double_value = Float64::get_scalar(&Float64Constant::value(NodeBase::cast_mut::<Float64Constant>(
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
                let float64_value = HoleyFloat64Constant::value(NodeBase::cast_mut::<HoleyFloat64Constant>(
                    &raw mut (*value).base.base,
                ));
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
                Self::call_builtin_args_3::<XMMRegister, { builtin::NewHeapNumber }, *mut XMMRegister, TupleXMMRegister>(
                    this,
                    &raw mut builtin_input_value,
                );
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
                Self::call_builtin_args_3::<XMMRegister, { builtin::NewHeapNumber }, *mut XMMRegister, TupleXMMRegister>(
                    this,
                    &raw mut builtin_input_value,
                );
                Self::move_register_register(this, dst, RETURN_REGISTER0);
                Assembler::bind(this as *mut Assembler, &raw mut done);
            }
            ValueRepresentation::Float64 => {
                Self::load_float64(this, builtin_input_value, src);
                Self::call_builtin_args_3::<XMMRegister, { builtin::NewHeapNumber }, *mut XMMRegister, TupleXMMRegister>(
                    this,
                    &raw mut builtin_input_value,
                );
                Self::move_register_register(this, dst, RETURN_REGISTER0);
            }
            ValueRepresentation::HoleyFloat64 => {
                let mut load_undefined = Label::new();
                let mut done = Label::new();
                Self::jump_if_hole_nan_operand(this, src, &raw mut load_undefined, LabelDistance::Near);
                Self::jump_if_undefined_nan_operand(this, src, &raw mut load_undefined, LabelDistance::Near);
                Self::load_float64(this, builtin_input_value, src);
                Self::call_builtin_args_3::<XMMRegister, { builtin::NewHeapNumber }, *mut XMMRegister, TupleXMMRegister>(
                    this,
                    &raw mut builtin_input_value,
                );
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
                Self::call_builtin_args_3::<XMMRegister, { builtin::NewHeapNumber }, *mut XMMRegister, TupleXMMRegister>(
                    this,
                    &raw mut builtin_input_value,
                );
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
                    Condition::EQUAL,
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
                    Condition::EQUAL,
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
                    BitField::<bool, 1, 1, u8>::MASK_BOOL,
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
                    Condition::NOT_EQUAL,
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
                    Condition::LESS_THAN,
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

    pub unsafe fn check_and_emit_deferred_write_barrier_field(
        this: *mut Self,
        mut object: Register,
        mut offset: i32,
        mut value: Register,
        mut register_snapshot: RegisterSnapshot,
        mut value_is_compressed: ValueIsCompressed,
        value_can_be_smi: ValueCanBeSmi,
    ) {
        let mut done = ZoneLabelRef::from_maglev_assembler(this);
        let deferred_write_barrier = Self::make_deferred_code_ref_2::<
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
        >(
            this,
            Some(
                |masm: *mut Self,
                 done: usize,
                 object: u8,
                 offset: i32,
                 value: u8,
                 register_snapshot: RegisterSnapshot,
                 value_type: u32| {
                    let mut done: ZoneLabelRef = rt::same_bytes(done);
                    let mut object: Register = rt::same_bytes(object);
                    let mut value: Register = rt::same_bytes(value);
                    let value_type = ValueIsCompressed::from_raw(value_type);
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
                            Condition::EQUAL,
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
                            Self::move_register_register(masm, stub_object_reg, object);
                            object = stub_object_reg;
                        }
                        Self::set_slot_address_for_tagged_field(masm, slot_reg, object, offset);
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
                    Self::jump(masm, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
                },
            ),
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
        let mut scratch = TemporaryRegisterScope::acquire_scratch(temp);
        MacroAssembler::check_page_flag(
            this as *mut MacroAssembler,
            object,
            scratch,
            MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING_MASK.to_usize() as i32,
            Condition::NOT_EQUAL,
            deferred_write_barrier,
            LabelDistance::Far,
        );
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::deref(&raw mut done));
    }

    pub unsafe fn check_and_emit_deferred_write_barrier_fixed_array_element(
        this: *mut Self,
        mut object: Register,
        mut offset: Register,
        mut value: Register,
        mut register_snapshot: RegisterSnapshot,
        mut value_is_compressed: ValueIsCompressed,
        value_can_be_smi: ValueCanBeSmi,
    ) {
        let mut done = ZoneLabelRef::from_maglev_assembler(this);
        let deferred_write_barrier = Self::make_deferred_code_ref_2::<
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
        >(
            this,
            Some(
                |masm: *mut Self,
                 done: usize,
                 object: u8,
                 offset: u8,
                 value: u8,
                 register_snapshot: RegisterSnapshot,
                 value_type: u32| {
                    let mut done: ZoneLabelRef = rt::same_bytes(done);
                    let mut object: Register = rt::same_bytes(object);
                    let mut offset: Register = rt::same_bytes(offset);
                    let mut value: Register = rt::same_bytes(value);
                    let value_type = ValueIsCompressed::from_raw(value_type);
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
                            Condition::EQUAL,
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
                            Self::move_register_register(masm, scratch, offset);
                            offset = scratch;
                        }
                        if object.base.ne(stub_object_reg.base) {
                            // Move the object into the right register before setting the slot
                            // address, in case object == slot_reg and overridden by
                            // SetSlotAddress.
                            Self::move_register_register(masm, stub_object_reg, object);
                            object = stub_object_reg;
                        }
                        check!(!are_aliased(slot_reg, object, offset), c"!AreAliased(slot_reg, object, offset)");
                        Self::set_slot_address_for_fixed_array_element(masm, slot_reg, object, offset);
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
                    Self::jump(masm, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
                },
            ),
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
        let mut scratch = TemporaryRegisterScope::acquire_scratch(temp);
        MacroAssembler::check_page_flag(
            this as *mut MacroAssembler,
            object,
            scratch,
            MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING_MASK.to_usize() as i32,
            Condition::NOT_EQUAL,
            deferred_write_barrier,
            LabelDistance::Far,
        );
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::deref(&raw mut done));
    }

    pub unsafe fn check_and_emit_deferred_trusted_pointer_write_barrier(
        this: *mut Self,
        mut object: Register,
        mut offset: i32,
        mut value: Register,
        mut register_snapshot: RegisterSnapshot,
        mut tag: TrustedPointerTag,
    ) {
        let mut done = ZoneLabelRef::from_maglev_assembler(this);
        let deferred_write_barrier = Self::make_deferred_code_ref_2::<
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
        >(
            this,
            Some(
                |masm: *mut Self,
                 done: usize,
                 object: u8,
                 offset: i32,
                 value: u8,
                 register_snapshot: RegisterSnapshot,
                 tag: TrustedPointerTag| {
                    let mut done: ZoneLabelRef = rt::same_bytes(done);
                    let mut object: Register = rt::same_bytes(object);
                    rt::same_bytes::<_, Register>(value);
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
                        Self::move_register_register(masm, stub_object_reg, object);
                        object = stub_object_reg;
                    }
                    Self::set_slot_address_for_tagged_field(masm, slot_reg, object, offset);
                    Self::move_register_trusted_pointer_tag(masm, tag_reg, tag);
                    let save_fp_mode: SaveFPRegsMode = if !register_snapshot.live_double_registers.is_empty() {
                        SaveFPRegsMode::Save
                    } else {
                        SaveFPRegsMode::Ignore
                    };
                    Self::call_builtin(masm, Builtins::TrustedPointerBarrier(save_fp_mode));
                    MacroAssembler::pop_all(masm as *mut MacroAssembler, saved);
                    Self::jump(masm, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
                },
            ),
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
        Self::check_and_emit_deferred_write_barrier_field(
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
            const {
                assert!(
                    offset_of!(FixedArray, flexible_array_member_data) as i32
                        == offset_of!(WeakHomomorphicFixedArray, flexible_array_member_data) as i32
                )
            };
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
                Condition::GREATER_THAN_EQUAL,
                AbortReason::UnexpectedNegativeValue,
            );
        }
        Self::store_fixed_array_element_no_write_barrier(this, array, index, value);
        Self::check_and_emit_deferred_write_barrier_fixed_array_element(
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
        Self::compare_tagged_and_jump_if(this, return_val, Smi::zero(), Condition::EQUAL, fail, LabelDistance::Far);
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
    MacroAssembler::decode_field::<{ DECODE_FIELD_SHIFT_U32 }, { DECODE_FIELD_MASK_U32 }>(
        masm as *mut MacroAssembler,
        scratch1,
    );
    MaglevAssembler::jump_if_byte(
        masm,
        Condition::UNSIGNED_LESS_THAN_EQUAL,
        scratch1,
        ReduceInterruptBudgetForLoop::loop_depth(node),
        ZoneLabelRef::deref(&raw mut no_code_for_osr),
        LabelDistance::Far,
    );
    // If tiering is already in progress wait.
    const { assert!(BitField::<bool, 1, 1, u16>::MASK_BOOL as i32 <= 0xff) };
    MaglevAssembler::test_uint8_and_jump_if_any_set(
        masm,
        field_mem_operand(scratch0, offset_of!(FeedbackVector, flags) as i32),
        BitField::<bool, 1, 1, u16>::MASK_BOOL as u8,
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
        Condition::EQUAL,
        ZoneLabelRef::deref(&raw mut no_code_for_osr),
        LabelDistance::Far,
    );
    Assembler::bind(masm as *mut Assembler, &raw mut deopt);
    if V8_FLAGS.turbofan.to_bool() {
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
        if V8_FLAGS.maglev_osr.to_bool() {
            // In case we use maglev_osr, we need to explicitly know if there is
            // turbofan code waiting for us (i.e., ignore the
            // MaybeHasMaglevOsrCodeBit).
            MacroAssembler::decode_field::<
                { DECODE_FIELD_SHIFT_U32_BIT_FIELD_UNION },
                { DECODE_FIELD_MASK_U32_BIT_FIELD_UNION },
            >(this as *mut MacroAssembler, osr_state);
        }
        // The quick initial OSR check. If it passes, we proceed on to more
        // expensive OSR logic.
        Self::compare_int32_and_jump_if_i32(
            this,
            osr_state,
            ReduceInterruptBudgetForLoop::loop_depth(node),
            Condition::UNSIGNED_GREATER_THAN,
            Self::make_deferred_code_3::<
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
                *mut ReduceInterruptBudgetForLoop,
                *mut Register,
                Register,
                FeedbackSlot,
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
