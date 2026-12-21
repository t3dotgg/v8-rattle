// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-assembler-inl.h, src/maglev/maglev-assembler.cc, src/maglev/maglev-assembler.h

use std::marker::PhantomData;
use std::ptr;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::pointer_compression_is_enabled;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::unique_ptr;
use crate::lib::optional::optional_3;
use crate::lib::ranges::transform_view;
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_266_VALUE, SOURCE_LOCATION_IMPL_416_VALUE, SOURCE_LOCATION_IMPL_485_VALUE, source_location,
    source_location_impl,
};
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    GetBigint, TupleBuiltinStringPrototypeCharCodeOrCodePointAtModeRegisterSnapshot, TupleHandle, TupleI32IotaView,
    TupleInputMoveI32IotaView, TupleInputMoveI32MoveFeedbackVector, TupleInputMoveInputInput,
    TupleMaglevAssemblerCheckMapsWithMigration, TupleMaglevAssemblerCheckedObjectToIndex,
    TupleMaglevAssemblerI32RegisterSnapshot, TupleMaglevAssemblerI32ZoneLabelRef,
    TupleMaglevAssemblerInt32ModulusWithOverflow, TupleMaglevAssemblerIntPtrToNumber, TupleMaglevAssemblerMapRef,
    TupleMaglevAssemblerRegister, TupleMaglevAssemblerRegisterFeedbackSlot,
    TupleMaglevAssemblerRegisterMaybeGrowFastElements, TupleMaglevAssemblerRegisterMigrateMapIfNeeded,
    TupleMaglevAssemblerRegisterRegister, TupleMaglevAssemblerRegisterRegisterSnapshot,
    TupleMaglevAssemblerRegisterRegisterSnapshot_2, TupleMaglevAssemblerRegisterRegisterSnapshot_3,
    TupleMaglevAssemblerRegisterRegister_2, TupleMaglevAssemblerRegisterRegister_3,
    TupleMaglevAssemblerRegisterRegister_4, TupleMaglevAssemblerRegisterSnapshotRegister,
    TupleMaglevAssemblerRegisterSnapshotZoneLabelRef, TupleMaglevAssemblerRegisterStoreContextSlotWithWriteBarrier,
    TupleMaglevAssemblerRegisterZoneLabelRef, TupleMaglevAssemblerToNumberOrNumeric,
    TupleMaglevAssemblerUint32ToNumber, TupleMaglevAssemblerZoneLabelRefLoadContextSlot,
    TupleMaglevAssemblerZoneLabelRefRegister, TupleMaglevAssemblerZoneLabelRefXMMRegister,
    TupleMaglevAssemblerZoneLabelRefZoneLabelRef, TupleMaglevAssemblerZoneLabelRefZoneLabelRef_2,
    TupleObjectConversionRegister, TupleRegisterMapRef, TupleRegisterRegister, TupleRegisterRegisterSnapshot,
    TupleRegisterSnapshotMigrateMapIfNeeded, TupleRegisterSnapshotRegisterRegister,
    TupleRegisterSnapshotRegisterZoneLabelRef, TupleRegisterSnapshotZoneLabelRefI32,
    TupleRegisterSnapshotZoneLabelRefRegister, TupleRegisterZoneLabelRef, TupleZoneLabelRefFeedbackSlot,
    TupleZoneLabelRefMaybeGrowFastElements, TupleZoneLabelRefRegister, TupleZoneLabelRefRegisterSnapshotI32,
    TupleZoneLabelRefRegisterSnapshotI32_2, TupleZoneLabelRefRegisterSnapshotRegister, apply_move_3, get_mut_0_2,
    get_mut_0_4, get_mut_0_6, get_mut_0_tuple_2, make_tuple_with_arg, tuple, tuple_1, tuple_2, tuple_4, tuple_5,
    tuple_6, tuple_7,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{__integer_sequence_0, __integer_sequence_2};
use crate::lib::variant::variant_3;
use crate::src::base::bit_field::{BIT_FIELD_MASK_8, BitField};
use crate::src::base::iterator::{iterator_range, make_iterator_range};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::string_format::TupleCat;
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::base::template_utils::{
    Call, CallRegister, GetRegister, NewWithValue, TupleForEachWithIndexImpl, TupleForEachWithIndexImpl_2,
    TupleForEachWithIndexImpl_3, TupleForEachWithIndexImpl_4, TupleSliceImpl, TupleSliceImplRegister, tuple_drop,
    tuple_drop_input, tuple_drop_input_2, tuple_drop_input_3, tuple_drop_move, tuple_drop_tuple, tuple_drop_tuple_2,
    tuple_for_each_with_index, tuple_for_each_with_index_2, tuple_for_each_with_index_3, tuple_for_each_with_index_4,
    tuple_for_each_with_index_5, tuple_head, tuple_head_2, tuple_head_3, tuple_head_4, tuple_head_5,
};
use crate::src::baseline::baseline_compiler::GetRegisterParameter;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    AllocateDescriptor, AllocateDescriptorParameterIndices, CallApiCallbackOptimizedDescriptor,
    CallInterfaceDescriptor, CallWithSpreadDescriptor, ConstructWithFeedbackDescriptor,
    ConstructWithSpreadWithFeedbackDescriptor, CopyFastSmiOrObjectElementsDescriptor, DeletePropertyDescriptor,
    NewHeapNumberDescriptor, NewHeapNumberDescriptorParameterIndices, Registers, STACK_ARGUMENT_ORDER,
    StackArgumentOrder, StaticCallInterfaceDescriptor, StringSubstringDescriptor, TrustedPointerWriteBarrierDescriptor,
    WriteBarrierDescriptor,
};
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::macro_assembler::ComparisonMode;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::maglev_safepoint_table::{MaglevSafepointTableBuilder, MaglevSafepointTableBuilderSafepoint};
use crate::src::codegen::register::are_aliased;
use crate::src::codegen::reglist::{ALLOCATABLE_DOUBLE_REGISTERS, ALLOCATABLE_GENERAL_REGISTERS};
use crate::src::codegen::reglist_base::RegListBase;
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
use crate::src::compiler::backend::instruction::AllocatedOperand;
use crate::src::compiler::heap_refs::{MapRef, NativeContextRef};
use crate::src::copies::lib::tuple::{TupleInput, TupleInputInput, TupleRegister, TupleXMMRegister, TupleZoneLabelRef};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::gen_::intl_wasm::interface_descriptors::DetachContextCellDescriptor;
use crate::src::handles::handles::Handle_2;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_gen_state::{DeferredCodeInfo, MaglevCodeGenState, to_register};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_ir::{
    ArgsFromToClosure, AssertCondition, BuiltinStringPrototypeCharCodeOrCodePointAtMode,
    CallWithSpreadArgsNoSpreadClosure, CheckDerivedConstructResult, CheckMapsWithMigration,
    CheckMapsWithMigrationAndDeopt, CheckNumber, CheckType, CheckUint32IsSmi, CheckValueEqualsString,
    CheckedInternalizedString, CheckedObjectToIndex, ConstInput, Construct, ConstructWithSpreadArgsNoSpreadClosure,
    Float64Constant, FunctionEntryStackCheck, HandleNoHeapWritesInterrupt, HasInPrototypeChain, HoleyFloat64Constant,
    Input, Int32Constant, Int32DivideWithOverflow, Int32ModulusWithOverflow, Int32ToNumber, IntPtrConstant,
    IntPtrToNumber, LazyDeoptInfo, LoadContextSlot, LoadDictionaryField, MaybeGrowFastElements, MigrateMapIfNeeded,
    Node, NodeBase, Opcode, PolymorphicAccessInfo, ReduceInterruptBudgetForLoop, RegisterSnapshot, RootConstant,
    StoreContextSlotWithWriteBarrier, ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToNumberOrNumeric, Uint32Constant,
    Uint32ToNumber, ValueNode, ValueRepresentation,
};
use crate::src::maglev::x64::maglev_assembler_x64::{
    PushAllHelper, PushReverse, PushWithMasm, TemporaryRegisterScope, TemporaryRegisterScopeSavedData,
};
use crate::src::maglev::x64::maglev_ir_x64::{GenerateCodeClosure, ReduceInterruptBudgetType};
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
use crate::src::objects::js_objects::JSReceiver;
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
use crate::src::utils::utils::FeedbackSlot;
use crate::src::zone::zone::Zone;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::compiler::backend::instruction::InstructionOperand};

#[inline]
pub unsafe fn space_allocation_top_address(alloc_type: AllocationType) -> IsolateFieldId {
    if matches!(alloc_type, AllocationType::Young) {
        return IsolateFieldId::NewAllocationInfoTop;
    }
    rt::dcheck!(matches!(alloc_type, AllocationType::Old));
    IsolateFieldId::OldAllocationInfoTop
}

#[inline]
pub unsafe fn space_allocation_limit_address(alloc_type: AllocationType) -> IsolateFieldId {
    if matches!(alloc_type, AllocationType::Young) {
        return IsolateFieldId::NewAllocationInfoLimit;
    }
    rt::dcheck!(matches!(alloc_type, AllocationType::Old));
    IsolateFieldId::OldAllocationInfoLimit
}

#[inline]
pub unsafe fn allocate_builtin(alloc_type: AllocationType) -> Builtin {
    if matches!(alloc_type, AllocationType::Young) {
        return builtin::AllocateInYoungGeneration;
    }
    rt::dcheck!(matches!(alloc_type, AllocationType::Old));
    builtin::AllocateInOldGeneration
}

/// Label allowed to be passed to deferred code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneLabelRef {
    pub label: Ptr<Label>,
}

impl ZoneLabelRef {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { label: zone.make(Label::new()) } }

    #[inline]
    pub unsafe fn unsafe_from_label_pointer(label: Ptr<Label>) -> Self {
        // This is an unsafe operation, {label} must be zone allocated.
        Self::from_label(label)
    }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<Label> { self.label }

    /// Unsafe constructor. {label} must be zone allocated.
    #[inline]
    pub unsafe fn from_label(label: Ptr<Label>) -> Self { Self { label } }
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
    pub masm: Ptr<MaglevAssembler>,
    pub object: Register,
    pub map_count: usize,
    pub map: Register,
}

impl MapCompare {
    #[inline]
    pub unsafe fn get_object(&self) -> Register { self.object }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler {
    pub base: MacroAssembler,
    pub code_gen_state: Ptr<MaglevCodeGenState>,
    pub scratch_register_scope: Ptr<TemporaryRegisterScope>,
}

rt::derives!(MaglevAssembler, base: MacroAssembler);

impl MaglevAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { MacroAssembler::destroy(self); }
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
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, code_gen_state: Ptr<MaglevCodeGenState>) {
        MacroAssembler::construct_zone(
            self,
            isolate,
            variant_3::from_0::<_, Ptr<Ptr<Zone>>>(zone),
            CodeObjectRequired::new(false),
            unique_ptr::new(),
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MAGLEV_ASSEMBLER_VTABLE));
        self.m().code_gen_state = code_gen_state;
        self.m().scratch_register_scope = Ptr::null();
    }

    #[inline]
    pub unsafe fn get_allocatable_registers() -> RegListBase<Register> { ALLOCATABLE_GENERAL_REGISTERS }

    #[inline]
    pub unsafe fn get_allocatable_double_registers() -> RegListBase<XMMRegister> { ALLOCATABLE_DOUBLE_REGISTERS }

    #[inline]
    pub unsafe fn get_frame_pointer_offset_for_stack_slot(&self, operand: AllocatedOperand) -> i32 {
        let mut index = operand.index();
        if !matches!(operand.representation(), MachineRepresentation::Tagged) {
            index = index.wrapping_add(self.code_gen_state().tagged_slots());
        }
        self.get_frame_pointer_offset_for_stack_slot_i32(index)
    }

    #[inline]
    pub unsafe fn load_bit_field<const N: i32, const M: i32, const K: i32>(&self, result: Register, operand: Operand) {
        self.load_unsigned_field(result, operand, N);
        self.decode_field::<M, K>(result);
    }

    #[inline]
    pub unsafe fn get_deopt_label<NodeT: Copy>(&self, node: Ptr<NodeT>, reason: DeoptimizeReason) -> Ptr<Label> {
        let deopt_info = node.cast::<NodeBase>().eager_deopt_info_mut();
        // DCHECK_EQ(deopt_info->reason(), reason);
        if !matches!(deopt_info.reason(), DeoptimizeReason::Unknown) {}
        if deopt_info.deopt_entry_label().is_unused() {
            self.code_gen_state().push_eager_deopt(deopt_info);
            deopt_info.set_reason(reason);
        }
        node.cast::<NodeBase>().eager_deopt_info_mut().deopt_entry_label()
    }

    #[inline]
    pub unsafe fn emit_eager_deopt<NodeT: Copy>(&self, node: Ptr<NodeT>, reason: DeoptimizeReason)
    where
        NodeT: EmitEagerDeoptValue,
    {
        self.record_comment(
            string_view::of(c"-- jump to eager deopt"),
            SourceLocation::current(source_location { __ptr: <NodeT as EmitEagerDeoptValue>::value().p() }),
        );
        self.jump_to_deopt(self.get_deopt_label(node, reason));
    }

    #[inline]
    pub unsafe fn emit_eager_deopt_if<NodeT: Copy>(&self, cond: Condition, reason: DeoptimizeReason, node: Ptr<NodeT>)
    where
        NodeT: EmitEagerDeoptIfValue,
    {
        self.record_comment(
            string_view::of(c"-- Jump to eager deopt"),
            SourceLocation::current(source_location { __ptr: <NodeT as EmitEagerDeoptIfValue>::value().p() }),
        );
        self.jump_if(cond, self.get_deopt_label(node, reason), LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn emit_eager_deopt_if_smi<NodeT: Copy>(
        &self,
        node: Ptr<NodeT>,
        object: Register,
        reason: DeoptimizeReason,
    ) where
        NodeT: EmitEagerDeoptIfSmiValue,
    {
        self.record_comment(
            string_view::of(c"-- Jump to eager deopt"),
            SourceLocation::current(source_location { __ptr: <NodeT as EmitEagerDeoptIfSmiValue>::value().p() }),
        );
        self.jump_if_smi(object, self.get_deopt_label(node, reason), LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn emit_eager_deopt_if_not_smi<NodeT: Copy>(
        &self,
        node: Ptr<NodeT>,
        object: Register,
        reason: DeoptimizeReason,
    ) where
        NodeT: EmitEagerDeoptIfNotSmiValue,
    {
        self.record_comment(
            string_view::of(c"-- Jump to eager deopt"),
            SourceLocation::current(source_location { __ptr: <NodeT as EmitEagerDeoptIfNotSmiValue>::value().p() }),
        );
        self.jump_if_not_smi(object, self.get_deopt_label(node, reason), LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn make_deferred_code_2<
        Args0: Copy,
        Args2: Copy,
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
        T2_5: Copy,
        T2_6: Copy,
    >(
        &self,
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U, V, W, X)>,
        args: Ptr<Y>,
        args_2: Ptr<Z>,
        args_3: Ptr<T2>,
        args_4: Ptr<T2_2>,
        args_5: Ptr<T2_3>,
    ) -> Ptr<Label>
    where
        DeferredCodeInfoImpl<
            Option<unsafe fn(*mut Self, T, U, V, W, X)>,
            unsafe fn(*mut Self, T, U, V, W, X),
            tuple_5<Y, Z, T2, T2_2, T2_3>,
        >: NewObjectConversion<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, Args0, Ptr<T2_4>, Args2, Ptr<T2_5>, Ptr<T2_6>>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(self.p()));
        let deferred_code = self.compilation_info().zone().make(<DeferredCodeInfoImpl<
            Option<unsafe fn(*mut Self, T, U, V, W, X)>,
            unsafe fn(*mut Self, T, U, V, W, X),
            tuple_5<Y, Z, T2, T2_2, T2_3>,
        > as NewObjectConversion<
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
            Args0,
            Ptr<T2_4>,
            Args2,
            Ptr<T2_5>,
            Ptr<T2_6>,
        >>::new(
            self.compilation_info(),
            scratch_scope.copy_for_defer(),
            deferred_code_gen,
            *args,
            *args_2,
            *args_3,
            *args_4,
            *args_5,
        ));
        self.code_gen_state().push_deferred_code(deferred_code.cast());
        deferred_code.deferred_code_label.p()
    }

    #[inline]
    pub unsafe fn make_deferred_code_register<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        &self,
        deferred_code_gen: Option<unsafe fn(*mut Self, u8, u8, T, U, V, usize, W)>,
        args: Ptr<Register>,
        args_2: Ptr<Register>,
        args_3: Ptr<X>,
        args_4: Ptr<Y>,
        args_5: Ptr<Z>,
        args_6: Ptr<ZoneLabelRef>,
        args_7: Ptr<T2>,
    ) -> Ptr<Label>
    where
        DeferredCodeInfoImpl<
            Option<unsafe fn(*mut Self, u8, u8, T, U, V, usize, W)>,
            unsafe fn(*mut Self, u8, u8, T, U, V, usize, W),
            tuple_7<Register, Register, X, Y, Z, ZoneLabelRef, T2>,
        >: New3Registers<T, U, V, W, X, Y, Z, T2, Ptr<X>, Ptr<Y>, Ptr<T2_2>, Ptr<T2>>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(self.p()));
        let deferred_code = self.compilation_info().zone().make(<DeferredCodeInfoImpl<
            Option<unsafe fn(*mut Self, u8, u8, T, U, V, usize, W)>,
            unsafe fn(*mut Self, u8, u8, T, U, V, usize, W),
            tuple_7<Register, Register, X, Y, Z, ZoneLabelRef, T2>,
        > as New3Registers<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            Ptr<X>,
            Ptr<Y>,
            Ptr<T2_2>,
            Ptr<T2>,
        >>::new(
            self.compilation_info(),
            scratch_scope.copy_for_defer(),
            deferred_code_gen,
            *args,
            *args_2,
            *args_3,
            *args_4,
            *args_5,
            *args_6,
            *args_7,
        ));
        self.code_gen_state().push_deferred_code(deferred_code.cast());
        deferred_code.deferred_code_label.p()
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
        &self,
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U, V, W)>,
        args: Ptr<X>,
        args_2: Ptr<Y>,
        args_3: Ptr<Z>,
        args_4: Ptr<T2>,
    ) -> Ptr<Label>
    where
        DeferredCodeInfoImpl<
            Option<unsafe fn(*mut Self, T, U, V, W)>,
            unsafe fn(*mut Self, T, U, V, W),
            tuple_4<X, Y, Z, T2>,
        >: New2Registers<T, U, V, W, X, Y, Z, T2, Ptr<X>, Ptr<T2_2>, Ptr<T2_3>, Ptr<T2_4>>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(self.p()));
        let deferred_code = self.compilation_info().zone().make(<DeferredCodeInfoImpl<
            Option<unsafe fn(*mut Self, T, U, V, W)>,
            unsafe fn(*mut Self, T, U, V, W),
            tuple_4<X, Y, Z, T2>,
        > as New2Registers<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            Ptr<X>,
            Ptr<T2_2>,
            Ptr<T2_3>,
            Ptr<T2_4>,
        >>::new(
            self.compilation_info(),
            scratch_scope.copy_for_defer(),
            deferred_code_gen,
            *args,
            *args_2,
            *args_3,
            *args_4,
        ));
        self.code_gen_state().push_deferred_code(deferred_code.cast());
        deferred_code.deferred_code_label.p()
    }

    #[inline]
    pub unsafe fn make_deferred_code_fn<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        &self,
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U)>,
        args: Ptr<V>,
        args_2: Ptr<W>,
    ) -> Ptr<Label>
    where
        DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U)>, unsafe fn(*mut Self, T, U), X>:
            NewRegister<T, U, V, W, Ptr<V>, Ptr<Y>>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(self.p()));
        let deferred_code = self.compilation_info().zone().make(<DeferredCodeInfoImpl<
            Option<unsafe fn(*mut Self, T, U)>,
            unsafe fn(*mut Self, T, U),
            X,
        > as NewRegister<T, U, V, W, Ptr<V>, Ptr<Y>>>::new(
            self.compilation_info(),
            scratch_scope.copy_for_defer(),
            deferred_code_gen,
            *args,
            *args_2,
        ));
        self.code_gen_state().push_deferred_code(deferred_code.cast());
        deferred_code.deferred_code_label.p()
    }

    #[inline]
    pub unsafe fn make_deferred_code_ref<Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        &self,
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U, V)>,
        args: Ptr<W>,
        args_2: Ptr<X>,
        args_3: Ptr<Y>,
    ) -> Ptr<Label>
    where
        DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U, V)>, unsafe fn(*mut Self, T, U, V), tuple<W, X, Y>>:
            NewRegisterWithArgs<T, U, V, W, X, Y, Ptr<Z>, Ptr<X>, Args2>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(self.p()));
        let deferred_code =
            self.compilation_info().zone().make(<DeferredCodeInfoImpl<
                Option<unsafe fn(*mut Self, T, U, V)>,
                unsafe fn(*mut Self, T, U, V),
                tuple<W, X, Y>,
            > as NewRegisterWithArgs<T, U, V, W, X, Y, Ptr<Z>, Ptr<X>, Args2>>::new(
                self.compilation_info(),
                scratch_scope.copy_for_defer(),
                deferred_code_gen,
                *args,
                *args_2,
                *args_3,
            ));
        self.code_gen_state().push_deferred_code(deferred_code.cast());
        deferred_code.deferred_code_label.p()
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
        &self,
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U, V, u8, W, X)>,
        args: Ptr<Y>,
        args_2: Ptr<Z>,
        args_3: Ptr<T2>,
        args_4: Ptr<Register>,
        args_5: Ptr<T2_2>,
        args_6: Ptr<T2_3>,
    ) -> Ptr<Label>
    where
        DeferredCodeInfoImpl<
            Option<unsafe fn(*mut Self, T, U, V, u8, W, X)>,
            unsafe fn(*mut Self, T, U, V, u8, W, X),
            tuple_6<Y, Z, T2, Register, T2_2, T2_3>,
        >: NewBuiltinStringPrototypeCharCodeOrCodePointAtMode<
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
                Ptr<Y>,
                Ptr<Z>,
                Ptr<T2>,
                Ptr<T2_2>,
                Ptr<T2_3>,
            >,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(self.p()));
        let deferred_code = self.compilation_info().zone().make(<DeferredCodeInfoImpl<
            Option<unsafe fn(*mut Self, T, U, V, u8, W, X)>,
            unsafe fn(*mut Self, T, U, V, u8, W, X),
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
            Ptr<Y>,
            Ptr<Z>,
            Ptr<T2>,
            Ptr<T2_2>,
            Ptr<T2_3>,
        >>::new(
            self.compilation_info(),
            scratch_scope.copy_for_defer(),
            deferred_code_gen,
            *args,
            *args_2,
            *args_3,
            *args_4,
            *args_5,
            *args_6,
        ));
        self.code_gen_state().push_deferred_code(deferred_code.cast());
        deferred_code.deferred_code_label.p()
    }

    #[inline]
    pub unsafe fn make_deferred_code_ptr<T: Copy>(
        &self,
        deferred_code_gen: Option<unsafe fn(*mut Self, *mut T)>,
        args: Ptr<Ptr<T>>,
    ) -> Ptr<Label>
    where
        DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, *mut T)>, unsafe fn(*mut Self, *mut T), tuple_1<Ptr<T>>>:
            New<T>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(self.p()));
        let deferred_code = self.compilation_info().zone().make(<DeferredCodeInfoImpl<
            Option<unsafe fn(*mut Self, *mut T)>,
            unsafe fn(*mut Self, *mut T),
            tuple_1<Ptr<T>>,
        > as New<T>>::new(
            self.compilation_info(),
            scratch_scope.copy_for_defer(),
            deferred_code_gen,
            *args,
        ));
        self.code_gen_state().push_deferred_code(deferred_code.cast());
        deferred_code.deferred_code_label.p()
    }

    /// Note this doesn't take capturing lambdas by design, since state may
    /// change until `deferred_code_gen` is actually executed. Use either a
    /// non-capturing lambda, or a plain function pointer.
    #[inline]
    pub unsafe fn jump_to_deferred_if_ref<
        Args0: Copy,
        Args2: Copy,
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
        &self,
        cond: Condition,
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U, V, W, X)>,
        args: Ptr<Y>,
        args_2: Ptr<Z>,
        args_3: Ptr<T2>,
        args_4: Ptr<T2_2>,
        args_5: Ptr<T2_3>,
    ) where
        Option<unsafe fn(*mut Self, T, U, V, W, X)>:
            JumpToDeferredIfValue_3<Args0, Ptr<Z>, Args2, Ptr<T2_4>, Ptr<T2_3>>,
        DeferredCodeInfoImpl<
            Option<unsafe fn(*mut Self, T, U, V, W, X)>,
            unsafe fn(*mut Self, T, U, V, W, X),
            tuple_5<Y, Z, T2, T2_2, T2_3>,
        >: NewObjectConversion<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, Args0, Ptr<Z>, Args2, Ptr<T2_4>, Ptr<T2_3>>,
    {
        if FlagValues::CODE_COMMENTS.to_value() {
            self.record_comment(
                string_view::of(c"-- Jump to deferred code"),
                SourceLocation::current(source_location {
                    __ptr: <Option<unsafe fn(*mut Self, T, U, V, W, X)> as JumpToDeferredIfValue_3<
                        Args0,
                        Ptr<Z>,
                        Args2,
                        Ptr<T2_4>,
                        Ptr<T2_3>,
                    >>::value()
                    .p(),
                }),
            );
        }
        self.jump_if(
            cond,
            self.make_deferred_code_2::<Args0, Args2, T, U, V, W, X, _, _, _, _, _, Z, T2_4, T2_3>(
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
        T2_4: Copy,
    >(
        &self,
        cond: Condition,
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U, V, W)>,
        args: Ptr<X>,
        args_2: Ptr<Y>,
        args_3: Ptr<Z>,
        args_4: Ptr<T2>,
    ) where
        Option<unsafe fn(*mut Self, T, U, V, W)>: JumpToDeferredIfValue_2<Ptr<X>, Ptr<T2_2>, Ptr<T2_3>, Ptr<T2_4>>,
        DeferredCodeInfoImpl<
            Option<unsafe fn(*mut Self, T, U, V, W)>,
            unsafe fn(*mut Self, T, U, V, W),
            tuple_4<X, Y, Z, T2>,
        >: New2Registers<T, U, V, W, X, Y, Z, T2, Ptr<X>, Ptr<T2_2>, Ptr<T2_3>, Ptr<T2_4>>,
    {
        if FlagValues::CODE_COMMENTS.to_value() {
            self.record_comment(
                string_view::of(c"-- Jump to deferred code"),
                SourceLocation::current(source_location {
                    __ptr: <Option<unsafe fn(*mut Self, T, U, V, W)> as JumpToDeferredIfValue_2<
                        Ptr<X>,
                        Ptr<T2_2>,
                        Ptr<T2_3>,
                        Ptr<T2_4>,
                    >>::value()
                    .p(),
                }),
            );
        }
        self.jump_if(
            cond,
            self.make_deferred_code::<T, U, V, W, _, _, _, _, T2_2, T2_3, T2_4>(
                deferred_code_gen,
                args,
                args_2,
                args_3,
                args_4,
            ),
            LabelDistance::Far,
        );
    }

    #[inline]
    pub unsafe fn jump_to_deferred_if<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        &self,
        cond: Condition,
        deferred_code_gen: Option<unsafe fn(*mut Self, T, U, V)>,
        args: Ptr<W>,
        args_2: Ptr<X>,
        args_3: Ptr<Y>,
    ) where
        Option<unsafe fn(*mut Self, T, U, V)>: JumpToDeferredIfValue<Ptr<W>, Ptr<X>, Ptr<Z>>,
        DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, T, U, V)>, unsafe fn(*mut Self, T, U, V), tuple<W, X, Y>>:
            NewRegisterWithArgs<T, U, V, W, X, Y, Ptr<W>, Ptr<X>, Ptr<Z>>,
    {
        if FlagValues::CODE_COMMENTS.to_value() {
            self.record_comment(
                string_view::of(c"-- Jump to deferred code"),
                SourceLocation::current(source_location {
                    __ptr:
                        <Option<unsafe fn(*mut Self, T, U, V)> as JumpToDeferredIfValue<Ptr<W>, Ptr<X>, Ptr<Z>>>::value(
                        )
                        .p(),
                }),
            );
        }
        self.jump_if(
            cond,
            self.make_deferred_code_ref::<Ptr<Z>, T, U, V, _, _, _, W>(deferred_code_gen, args, args_2, args_3),
            LabelDistance::Far,
        );
    }

    #[inline]
    pub unsafe fn jump_to_deferred_if_2<T: Copy>(
        &self,
        cond: Condition,
        deferred_code_gen: Option<unsafe fn(*mut Self, *mut T)>,
        args: Ptr<Ptr<T>>,
    ) where
        Option<unsafe fn(*mut Self, *mut T)>: JumpToDeferredIfValue_4<Ptr<T>>,
        DeferredCodeInfoImpl<Option<unsafe fn(*mut Self, *mut T)>, unsafe fn(*mut Self, *mut T), tuple_1<Ptr<T>>>:
            New<T>,
    {
        if FlagValues::CODE_COMMENTS.to_value() {
            self.record_comment(
                string_view::of(c"-- Jump to deferred code"),
                SourceLocation::current(source_location {
                    __ptr: <Option<unsafe fn(*mut Self, *mut T)> as JumpToDeferredIfValue_4<Ptr<T>>>::value().p(),
                }),
            );
        }
        self.jump_if(cond, self.make_deferred_code_ptr(deferred_code_gen, args), LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn compare_root_and_emit_eager_deopt_if<NodeT: Copy>(
        &self,
        reg: Register,
        index: RootIndex,
        cond: Condition,
        reason: DeoptimizeReason,
        node: Ptr<NodeT>,
    ) where
        NodeT: EmitEagerDeoptIfValue,
    {
        self.compare_root_register(reg, index, ComparisonMode::Default);
        self.emit_eager_deopt_if(cond, reason, node);
    }

    #[inline]
    pub unsafe fn call_builtin_args<
        const BUILTIN: i32,
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        Args3: Copy,
        Args4: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
    >(
        &self,
        args: Ptr<Args0>,
        args_2: Ptr<T>,
        args_3: Ptr<Args2>,
        args_4: Ptr<Args3>,
        args_5: Ptr<U>,
    ) where
        Ptr<Self>: MoveArgumentsForBuiltinNativeContextInput<Args0, T, Args2, Args3, U, BUILTIN, Args1, Args4, V>,
    {
        <Ptr<Self> as MoveArgumentsForBuiltinNativeContextInput<Args0, T, Args2, Args3, U, BUILTIN, Args1, Args4, V>>::move_arguments_for_builtin(self.p(), args, args_2, args_3, args_4, args_5);
        self.call_builtin(BUILTIN);
    }

    #[inline]
    pub unsafe fn call_builtin_args_with_3_args<
        const BUILTIN: i32,
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        const N: usize,
        const M: usize,
        X: Copy,
        Y: Copy,
        Z: Copy,
    >(
        &self,
        args: Ptr<T>,
        args_2: Ptr<U>,
        args_3: Ptr<V>,
    ) where
        Ptr<Self>: MoveArgumentsForBuiltinWith2Args<T, U, V, BUILTIN, Args0, Args1, Args2, W, N, M, X, Y, Z>,
    {
        <Ptr<Self> as MoveArgumentsForBuiltinWith2Args<T, U, V, BUILTIN, Args0, Args1, Args2, W, N, M, X, Y, Z>>::move_arguments_for_builtin(self.p(), args, args_2, args_3);
        self.call_builtin(BUILTIN);
    }

    #[inline]
    pub unsafe fn call_builtin_args_with_2_args<
        const BUILTIN: i32,
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        const N: usize,
        const M: usize,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        &self,
        args: Ptr<T>,
        args_2: Ptr<U>,
    ) where
        Ptr<Self>: MoveArgumentsForBuiltinWithArgs<T, U, BUILTIN, Args0, Args1, V, N, M, W, X, Y>,
    {
        <Ptr<Self> as MoveArgumentsForBuiltinWithArgs<T, U, BUILTIN, Args0, Args1, V, N, M, W, X, Y>>::move_arguments_for_builtin(self.p(), args, args_2);
        self.call_builtin(BUILTIN);
    }

    #[inline]
    pub unsafe fn call_builtin_args_3<
        const BUILTIN: i32,
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        Args3: Copy,
        T: Copy,
        U: Copy,
    >(
        &self,
        args: Ptr<Args0>,
        args_2: Ptr<T>,
        args_3: Ptr<Args2>,
        args_4: Ptr<Args3>,
    ) where
        Ptr<Self>: MoveArgumentsForBuiltinNativeContext<Args0, T, Args2, Args3, BUILTIN, Args1, U>,
    {
        <Ptr<Self> as MoveArgumentsForBuiltinNativeContext<Args0, T, Args2, Args3, BUILTIN, Args1, U>>::move_arguments_for_builtin(self.p(), args, args_2, args_3, args_4);
        self.call_builtin(BUILTIN);
    }

    #[inline]
    pub unsafe fn call_builtin_args_2<const BUILTIN: i32, Args1: Copy, Args3: Copy, Args5: Copy, Args6: Copy, T: Copy>(
        &self,
        args: Ptr<Input>,
        args_2: Ptr<Args1>,
        args_3: Ptr<Input>,
        args_4: Ptr<Args3>,
        args_5: Ptr<Args3>,
        args_6: Ptr<Args5>,
        args_7: Ptr<Args6>,
    ) where
        Ptr<Self>: MoveArgumentsForBuiltinWith6Args<Args1, Args3, Args5, Args6, BUILTIN, T>,
    {
        <Ptr<Self> as MoveArgumentsForBuiltinWith6Args<Args1, Args3, Args5, Args6, BUILTIN, T>>::move_arguments_for_builtin(self.p(), args, args_2, args_3, args_4, args_5, args_6, args_7);
        self.call_builtin(BUILTIN);
    }

    #[inline]
    pub unsafe fn call_builtin_args_with_arg<const BUILTIN: i32, Args0: Copy, T: Copy, U: Copy>(&self, args: Ptr<T>)
    where
        Ptr<Self>: MoveArgumentsForBuiltin<T, BUILTIN, Args0, U>,
    {
        <Ptr<Self> as MoveArgumentsForBuiltin<T, BUILTIN, Args0, U>>::move_arguments_for_builtin(self.p(), args);
        self.call_builtin(BUILTIN);
    }

    #[inline]
    pub unsafe fn call_builtin_args_feedback_vector<
        const BUILTIN: i32,
        Args1: Copy,
        Args2: Copy,
        Args3: Copy,
        T: Copy,
        U: Copy,
    >(
        &self,
        args: Ptr<Input>,
        args_2: Ptr<T>,
        args_3: Ptr<U>,
        args_4: Ptr<Args3>,
        args_5: Ptr<TaggedTaggedIndex>,
        args_6: Ptr<Handle_2<FeedbackVector>>,
    ) where
        Ptr<tuple_5<T, U, Args3, TaggedTaggedIndex, Handle_2<FeedbackVector>>>: TupleForEachWithIndexImpl_3<
                MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Args1, Args2, Args3>,
                Ptr<MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Args1, Args2, Args3>>,
            >,
    {
        move_arguments_for_builtin_tagged_index::<BUILTIN, Args1, Args2, _, _, _>(
            self.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        self.call_builtin(BUILTIN);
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
    pub unsafe fn native_context(&self) -> NativeContextRef { self.code_gen_state().broker().target_native_context() }

    #[inline]
    pub unsafe fn code_gen_state(&self) -> Ptr<MaglevCodeGenState> { self.code_gen_state }

    #[inline]
    pub unsafe fn safepoint_table_builder(&self) -> Ptr<MaglevSafepointTableBuilder> {
        self.code_gen_state().safepoint_table_builder()
    }

    #[inline]
    pub unsafe fn compilation_info(&self) -> Ptr<MaglevCompilationInfo> { self.code_gen_state().compilation_info() }

    #[inline]
    pub unsafe fn scratch_register_scope(&self) -> Ptr<TemporaryRegisterScope> { self.scratch_register_scope }

    #[inline]
    pub unsafe fn get_frame_pointer_offset_for_stack_slot_i32(&self, index: i32) -> i32 {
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
    type_info: ptr::null(),
    slots: MaglevAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        aborted_code_generation: |p0| unsafe { Ptr::new(p0 as *mut AssemblerBase).aborted_code_generation() },
        patch_in_heap_number_request: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Assembler).patch_in_heap_number_request(p1, rt::same_bytes(p2))
        },
        load_from_constants_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MacroAssembler).load_from_constants_table(rt::same_bytes(p1), p2)
        },
        load_root_register_offset: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MacroAssembler).load_root_register_offset(rt::same_bytes(p1), p2)
        },
        load_root_relative: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MacroAssembler).load_root_relative(rt::same_bytes(p1), p2)
        },
        store_root_relative: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MacroAssembler).store_root_relative(p1, rt::same_bytes(p2))
        },
        load_root: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MacroAssembler).load_root(rt::same_bytes(p1), RootIndex::from_raw(p2))
        },
    },
},));

/// Shared logic for per-architecture TemporaryRegisterScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporaryRegisterScopeBase {
    pub masm: Ptr<MaglevAssembler>,
    pub prev_scope: Ptr<TemporaryRegisterScope>,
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
    pub unsafe fn construct(&self, masm: Ptr<MaglevAssembler>) {
        self.m().masm = masm;
        self.m().prev_scope = masm.scratch_register_scope;
        if !masm.scratch_register_scope.is_null() {
            self.m().available = self.prev_scope.available;
        } else {
            self.m().available = RegListBase::<Register>::new();
        }
        if !masm.scratch_register_scope.is_null() {
            self.m().available_double = self.prev_scope.available_double;
        } else {
            self.m().available_double = RegListBase::<XMMRegister>::new();
        }
        self.masm.m().scratch_register_scope = self.p().cast();
    }

    #[inline]
    pub unsafe fn construct_with_saved_data(
        &self,
        masm: Ptr<MaglevAssembler>,
        saved_data: TemporaryRegisterScopeBaseSavedData,
    ) {
        self.m().masm = masm;
        self.m().prev_scope = masm.scratch_register_scope;
        self.m().available = saved_data.available;
        self.m().available_double = saved_data.available_double;
        self.masm.m().scratch_register_scope = self.p().cast();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.masm.m().scratch_register_scope = self.prev_scope;
        // TODO(leszeks): Clear used registers.
    }

    #[inline]
    pub unsafe fn reset_to_default(&self) {
        self.m().available = RegListBase::<Register>::new();
        self.m().available_double = RegListBase::<XMMRegister>::new();
        self.p().cast::<TemporaryRegisterScope>().reset_to_default_impl();
    }

    #[inline]
    pub unsafe fn acquire(&self) -> Register {
        check!(!self.available.is_empty(), c"!available_.is_empty()");
        self.available.pop_first()
    }

    #[inline]
    pub unsafe fn include(&self, list: RegListBase<Register>) {
        // DCHECK((list - ALLOCATABLE_GENERAL_REGISTERS).is_empty());
        self.m().available = self.available.bitor(list);
    }

    #[inline]
    pub unsafe fn acquire_double(&self) -> XMMRegister {
        check!(!self.available_double.is_empty(), c"!available_double_.is_empty()");
        self.available_double.pop_first()
    }

    #[inline]
    pub unsafe fn include_double(&self, list: RegListBase<XMMRegister>) {
        // DCHECK((list - ALLOCATABLE_DOUBLE_REGISTERS).is_empty());
        self.m().available_double = self.available_double.bitor(list);
    }

    #[inline]
    pub unsafe fn available(&self) -> RegListBase<Register> { self.available }

    #[inline]
    pub unsafe fn set_available(&self, list: RegListBase<Register>) { self.m().available = list; }

    #[inline]
    pub unsafe fn copy_for_defer_base(&self) -> TemporaryRegisterScopeBaseSavedData {
        TemporaryRegisterScopeBaseSavedData { available: self.available, available_double: self.available_double }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveRegisterStateForCall {
    pub masm: Ptr<MaglevAssembler>,
    pub snapshot: RegisterSnapshot,
}

impl SaveRegisterStateForCall {
    #[inline]
    pub unsafe fn new(masm: Ptr<MaglevAssembler>, snapshot: RegisterSnapshot) -> Self {
        let this = Self { masm, snapshot };
        masm.push_all(this.snapshot.live_registers);
        masm.push_all_xmm_register(this.snapshot.live_double_registers, DOUBLE_SIZE);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.masm.pop_all_xmm_register(self.snapshot.live_double_registers, DOUBLE_SIZE);
        self.masm.pop_all(self.snapshot.live_registers);
    }

    #[inline]
    pub unsafe fn define_safepoint(&self) {
        // TODO(leszeks): Avoid emitting safepoints when there are no registers to
        // save.
        rt::object!(
            MaglevSafepointTableBuilderSafepoint,
            safepoint = self.masm.safepoint_table_builder().define_safepoint(self.masm.cast())
        );
        let mut pushed_reg_index: i32 = 0;
        let begin = self.snapshot.live_registers.begin();
        let end = self.snapshot.live_registers.end();
        while begin.ne(end) {
            let reg = begin.deref();
            if self.snapshot.live_tagged_registers.has(reg) {
                safepoint.define_tagged_register(pushed_reg_index);
            }
            pushed_reg_index = pushed_reg_index.wrapping_add(1);
            begin.inc();
        }
        let num_double_slots =
            (self.snapshot.live_double_registers.count() as i32).wrapping_mul(DOUBLE_SIZE / SYSTEM_POINTER_SIZE);
        safepoint.set_num_extra_spill_slots(pushed_reg_index.wrapping_add(num_double_slots) as u8);
    }
}

impl rt::Destroy for SaveRegisterStateForCall {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveRegisterStateForCall) { SaveRegisterStateForCall::destroy(&*this) }
}

impl ZoneLabelRef {
    #[inline]
    pub unsafe fn from_maglev_assembler(masm: Ptr<MaglevAssembler>) -> Self {
        Self::new(masm.compilation_info().zone())
    }
}

impl MaglevAssembler {
    // ---
    // Deopt
    // ---

    #[inline]
    pub unsafe fn is_deopt_label(&self, label: Ptr<Label>) -> bool {
        let range = self.code_gen_state.eager_deopts();
        for deopt in rt::values(range.begin().__i, range.end().__i) {
            if deopt.deopt_entry_label() == label {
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
    pub unsafe fn dec(&self) -> Ptr<Self> {
        self.m().count = self.count.wrapping_sub(1);
        self.p()
    }

    #[inline]
    pub unsafe fn ne(self, that: Self) -> bool { self.count != that.count }
}

pub unsafe fn repeat_value(val: Register, count: i32) -> iterator_range<RepeatIterator> {
    make_iterator_range(RepeatIterator::new(val, 0), RepeatIterator::new(val, count))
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
    pub _of: PhantomData<T>,
}

impl<T: Copy> CopyForDeferredByValue<T> {
    #[inline]
    pub unsafe fn copy(compilation_info: Ptr<MaglevCompilationInfo>, node: T) -> T { node }
}

pub unsafe fn copy_for_deferred<T: Copy>(compilation_info: Ptr<MaglevCompilationInfo>, value: T) -> T {
    CopyForDeferredByValue::copy(compilation_info, value)
}

pub unsafe fn copy_for_deferred_mut<T: Copy>(compilation_info: Ptr<MaglevCompilationInfo>, value: T) -> T {
    CopyForDeferredByValue::copy(compilation_info, value)
}

pub unsafe fn copy_for_deferred_mut_map_compare(
    compilation_info: Ptr<MaglevCompilationInfo>,
    value: Ptr<MapCompare>,
) -> MapCompare {
    CopyForDeferredByValue::copy(compilation_info, *value)
}

pub unsafe fn copy_for_deferred_copy<T: Copy>(compilation_info: Ptr<MaglevCompilationInfo>, value: T) -> T {
    CopyForDeferredByValue::copy(compilation_info, value)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCodeInfoImpl<Function, T, U> {
    pub base: DeferredCodeInfo,
    pub function: Option<T>,
    pub args: U,
    pub deferred_scratch: TemporaryRegisterScopeSavedData,
    pub _of: PhantomData<Function>,
}

rt::derives!([Function: Copy, T: Copy, U: Copy] DeferredCodeInfoImpl<Function, T, U>, base: DeferredCodeInfo);

pub type DeferredCodeInfoImplGenerateCodeClosure = DeferredCodeInfoImpl<
    GenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize),
    tuple_4<XMMRegister, XMMRegister, XMMRegister, ZoneLabelRef>,
>;

pub type DeferredCodeInfoImplFn = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>,
    unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize),
    TupleObjectConversionRegister,
>;

pub type DeferredCodeInfoImplFn_2 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
    TupleRegisterRegister,
>;

pub type DeferredCodeInfoImplFn_3 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize),
    TupleRegisterRegisterSnapshot,
>;

pub type DeferredCodeInfoImplFn_4 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber),
    TupleRegisterZoneLabelRef,
>;

pub type DeferredCodeInfoImplFn_5 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize),
    tuple_4<Register, Register, Ptr<LoadContextSlot>, ZoneLabelRef>,
>;

pub type DeferredCodeInfoImplFn_6 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16),
    TupleRegisterMapRef,
>;

pub type DeferredCodeInfoImplFn_7 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex),
    tuple_4<Register, Register, ZoneLabelRef, Ptr<CheckedObjectToIndex>>,
>;

pub type DeferredCodeInfoImplFn_8 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber),
    tuple_4<Register, Register, ZoneLabelRef, Ptr<IntPtrToNumber>>,
>;

pub type DeferredCodeInfoImplFn_9 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber),
    tuple_4<Register, Register, ZoneLabelRef, Ptr<Uint32ToNumber>>,
>;

pub type DeferredCodeInfoImplFn_10 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize),
    tuple_4<Register, Register, ZoneLabelRef, ZoneLabelRef>,
>;

pub type DeferredCodeInfoImplFn_11 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
    unsafe fn(*mut MaglevAssembler, u8, usize),
    crate::src::copies::lib::tuple::TupleRegisterZoneLabelRef,
>;

pub type DeferredCodeInfoImplFn_12 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
    unsafe fn(*mut MaglevAssembler, u8, usize, usize),
    tuple<Register, ZoneLabelRef, ZoneLabelRef>,
>;

pub type DeferredCodeInfoImplFn_13 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize),
    tuple<XMMRegister, Register, ZoneLabelRef>,
>;

pub type DeferredCodeInfoImplFn_14 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize),
    tuple_4<XMMRegister, Register, ZoneLabelRef, ZoneLabelRef>,
>;

pub type DeferredCodeInfoImplFn_15 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>,
    unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8),
    TupleBuiltinStringPrototypeCharCodeOrCodePointAtModeRegisterSnapshot,
>;

pub type DeferredCodeInfoImplFn_16 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>,
    unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult),
    tuple_1<Ptr<CheckDerivedConstructResult>>,
>;

pub type DeferredCodeInfoImplFn_17 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>,
    unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8),
    tuple<Ptr<CheckValueEqualsString>, ZoneLabelRef, DeoptimizeReason>,
>;

pub type DeferredCodeInfoImplFn_18 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize),
    TupleRegisterSnapshotZoneLabelRefI32,
>;

pub type DeferredCodeInfoImplFn_19 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize),
    TupleRegisterSnapshotZoneLabelRefRegister,
>;

pub type DeferredCodeInfoImplFn_20 = DeferredCodeInfoImpl<
    Option<
        unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    >,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    TupleRegisterSnapshotRegisterRegister,
>;

pub type DeferredCodeInfoImplFn_21 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt),
    tuple<RegisterSnapshot, MapCompare, Ptr<CheckMapsWithMigrationAndDeopt>>,
>;

pub type DeferredCodeInfoImplFn_22 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8),
    TupleRegisterSnapshotRegisterZoneLabelRef,
>;

pub type DeferredCodeInfoImplFn_23 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded),
    TupleRegisterSnapshotMigrateMapIfNeeded,
>;

pub type DeferredCodeInfoImplFn_24 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration),
    tuple_4<RegisterSnapshot, ZoneLabelRef, MapCompare, Ptr<CheckMapsWithMigration>>,
>;

pub type DeferredCodeInfoImplFn_25 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>,
    unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable),
    tuple_1<Ptr<ThrowIfNotCallable>>,
>;

pub type DeferredCodeInfoImplFn_26 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>,
    unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor),
    tuple_1<Ptr<ThrowIfNotSuperConstructor>>,
>;

pub type DeferredCodeInfoImplFn_27 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>,
    unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole),
    tuple_1<Ptr<ThrowReferenceErrorIfTdzHole>>,
>;

pub type DeferredCodeInfoImplFn_28 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>,
    unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole),
    tuple_1<Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>>,
>;

pub type DeferredCodeInfoImplFn_29 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>,
    unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole),
    tuple_1<Ptr<ThrowSuperNotCalledIfTdzHole>>,
>;

pub type DeferredCodeInfoImplFn_30 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>,
    unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag),
    TupleZoneLabelRefRegisterSnapshotI32,
>;

pub type DeferredCodeInfoImplFn_31 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>,
    unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32),
    TupleZoneLabelRefRegisterSnapshotI32_2,
>;

pub type DeferredCodeInfoImplFn_32 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements)>,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements),
    TupleZoneLabelRefMaybeGrowFastElements,
>;

pub type DeferredCodeInfoImplFn_33 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32),
    TupleZoneLabelRefRegisterSnapshotRegister,
>;

pub type DeferredCodeInfoImplFn_34 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow)>,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow),
    tuple_4<ZoneLabelRef, Register, Register, Ptr<Int32ModulusWithOverflow>>,
>;

pub type DeferredCodeInfoImplFn_35 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot),
    tuple_4<ZoneLabelRef, Register, Register, RegisterSnapshot>,
>;

pub type DeferredCodeInfoImplFn_36 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>,
    unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow),
    tuple<ZoneLabelRef, Register, Ptr<Int32DivideWithOverflow>>,
>;

pub type DeferredCodeInfoImplFn_37 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>,
    unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow),
    tuple<ZoneLabelRef, Register, Ptr<Int32ModulusWithOverflow>>,
>;

pub type DeferredCodeInfoImplFn_38 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8),
    tuple_4<ZoneLabelRef, Ptr<CheckedInternalizedString>, Register, Register>,
>;

pub type DeferredCodeInfoImplFn_39 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32),
    tuple_4<ZoneLabelRef, Ptr<FunctionEntryStackCheck>, Builtin, i32>,
>;

pub type DeferredCodeInfoImplFn_40 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8),
    TupleZoneLabelRefRegister,
>;

pub type DeferredCodeInfoImplFn_41 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut Node),
    TupleZoneLabelRef,
>;

pub type DeferredCodeInfoImplFn_42 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32),
    tuple<ZoneLabelRef, Ptr<Node>, ReduceInterruptBudgetType>,
>;

pub type DeferredCodeInfoImplFn_43 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32),
    TupleZoneLabelRefFeedbackSlot,
>;

pub type DeferredCodeInfoImplFn_44 = DeferredCodeInfoImpl<
    Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>,
    unsafe fn(*mut MaglevAssembler, usize, usize, u8),
    tuple<ZoneLabelRef, ZoneLabelRef, Register>,
>;

impl DeferredCodeInfoImplGenerateCodeClosure {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize)>,
        args: XMMRegister,
        args_2: XMMRegister,
        args_3: XMMRegister,
        args_4: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::with_4_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>,
        args: ObjectConversion,
        args_2: Register,
        args_3: Register,
        args_4: Ptr<ToNumberOrNumeric>,
        args_5: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleObjectConversionRegister::with_5_values_0(
                copy_for_deferred(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred(compilation_info, args_4),
                copy_for_deferred_mut(compilation_info, args_5),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_2 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<
            unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
        >,
        args: Register,
        args_2: Register,
        args_3: Register,
        args_4: Register,
        args_5: Ptr<StoreContextSlotWithWriteBarrier>,
        args_6: ZoneLabelRef,
        args_7: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterRegister::new_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
                copy_for_deferred(compilation_info, args_5),
                copy_for_deferred_mut(compilation_info, args_6),
                copy_for_deferred_mut(compilation_info, args_7),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_2_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_3 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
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
            args: TupleRegisterRegisterSnapshot::with_5_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_copy(compilation_info, args_4),
                copy_for_deferred_mut(compilation_info, args_5),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_3_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_4 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber)>,
        args: Register,
        args_2: Register,
        args_3: Register,
        args_4: ZoneLabelRef,
        args_5: Ptr<Int32ToNumber>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterZoneLabelRef::with_5_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
                copy_for_deferred(compilation_info, args_5),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_4_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_5 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>,
        args: Register,
        args_2: Register,
        args_3: Ptr<LoadContextSlot>,
        args_4: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::with_4_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_5_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_6 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
        args: Register,
        args_2: Register,
        args_3: RegisterSnapshot,
        args_4: MapRef,
        args_5: bool,
        args_6: ZoneLabelRef,
        args_7: optional_3<Register>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterMapRef::new_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_copy(compilation_info, args_3),
                copy_for_deferred_copy(compilation_info, args_4),
                copy_for_deferred_mut(compilation_info, args_5),
                copy_for_deferred_mut(compilation_info, args_6),
                copy_for_deferred_mut(compilation_info, args_7),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_6_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_7 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex)>,
        args: Register,
        args_2: Register,
        args_3: ZoneLabelRef,
        args_4: Ptr<CheckedObjectToIndex>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::with_4_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred(compilation_info, args_4),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_7_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_8 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber)>,
        args: Register,
        args_2: Register,
        args_3: ZoneLabelRef,
        args_4: Ptr<IntPtrToNumber>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::with_4_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred(compilation_info, args_4),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_8_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_9 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber)>,
        args: Register,
        args_2: Register,
        args_3: ZoneLabelRef,
        args_4: Ptr<Uint32ToNumber>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::with_4_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred(compilation_info, args_4),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_9_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_10 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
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
            args: tuple_4::with_4_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_10_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_11 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
        args: Register,
        args_2: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: crate::src::copies::lib::tuple::TupleRegisterZoneLabelRef::new(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_11_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_12 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
        args: Register,
        args_2: ZoneLabelRef,
        args_3: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::with_3_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_12_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_13 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>,
        args: XMMRegister,
        args_2: Register,
        args_3: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::with_3_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_13_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_14 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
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
            args: tuple_4::with_4_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_14_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_15 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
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
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
                copy_for_deferred_mut(compilation_info, args_5),
                copy_for_deferred_mut(compilation_info, args_6),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_15_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_16 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>,
        args: Ptr<CheckDerivedConstructResult>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_1::new_2(copy_for_deferred(compilation_info, args)),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_16_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_17 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>,
        args: Ptr<CheckValueEqualsString>,
        args_2: ZoneLabelRef,
        args_3: DeoptimizeReason,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::with_3_values_0(
                copy_for_deferred(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred(compilation_info, args_3),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_17_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_18 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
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
            args: TupleRegisterSnapshotZoneLabelRefI32::with_5_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
                copy_for_deferred_mut(compilation_info, args_5),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_18_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_19 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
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
            args: TupleRegisterSnapshotZoneLabelRefRegister::with_5_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
                copy_for_deferred_mut(compilation_info, args_5),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_19_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_20 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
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
        args_7: Ptr<HasInPrototypeChain>,
        args_8: ZoneLabelRef,
        args_9: ZoneLabelRef,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterSnapshotRegisterRegister::new(
                copy_for_deferred_copy(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
                copy_for_deferred_mut(compilation_info, args_5),
                copy_for_deferred_mut(compilation_info, args_6),
                copy_for_deferred(compilation_info, args_7),
                copy_for_deferred_mut(compilation_info, args_8),
                copy_for_deferred_mut(compilation_info, args_9),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_20_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_21 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<
            unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt),
        >,
        args: RegisterSnapshot,
        args_2: Ptr<MapCompare>,
        args_3: Ptr<CheckMapsWithMigrationAndDeopt>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args:
                tuple::<RegisterSnapshot, MapCompare, Ptr<CheckMapsWithMigrationAndDeopt>>::with_3_values_0_map_compare(
                    copy_for_deferred_copy(compilation_info, args),
                    Ptr::to(&mut copy_for_deferred_mut_map_compare(compilation_info, args_2)),
                    copy_for_deferred(compilation_info, args_3),
                ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_21_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_22 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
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
            args: TupleRegisterSnapshotRegisterZoneLabelRef::with_5_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
                copy_for_deferred_mut(compilation_info, args_5),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_22_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_23 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
        args: RegisterSnapshot,
        args_2: ZoneLabelRef,
        args_3: Register,
        args_4: Register,
        args_5: Ptr<MigrateMapIfNeeded>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleRegisterSnapshotMigrateMapIfNeeded::with_5_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
                copy_for_deferred(compilation_info, args_5),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_23_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_24 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<
            unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration),
        >,
        args: RegisterSnapshot,
        args_2: ZoneLabelRef,
        args_3: Ptr<MapCompare>,
        args_4: Ptr<CheckMapsWithMigration>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::with_4_values_0_move(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                Ptr::to(&mut copy_for_deferred_mut_map_compare(compilation_info, args_3)),
                copy_for_deferred(compilation_info, args_4),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_24_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_25 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>,
        args: Ptr<ThrowIfNotCallable>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_1::new_2(copy_for_deferred(compilation_info, args)),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_25_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_26 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>,
        args: Ptr<ThrowIfNotSuperConstructor>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_1::new_2(copy_for_deferred(compilation_info, args)),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_26_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_27 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>,
        args: Ptr<ThrowReferenceErrorIfTdzHole>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_1::new_2(copy_for_deferred(compilation_info, args)),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_27_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_28 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>,
        args: Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_1::new_2(copy_for_deferred(compilation_info, args)),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_28_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_29 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>,
        args: Ptr<ThrowSuperNotCalledIfTdzHole>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_1::new_2(copy_for_deferred(compilation_info, args)),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_29_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_30 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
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
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
                copy_for_deferred_mut(compilation_info, args_5),
                copy_for_deferred_mut(compilation_info, args_6),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_30_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_31 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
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
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
                copy_for_deferred_mut(compilation_info, args_5),
                copy_for_deferred_mut(compilation_info, args_6),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_31_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_32 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements)>,
        args: ZoneLabelRef,
        args_2: Register,
        args_3: Register,
        args_4: Register,
        args_5: Ptr<MaybeGrowFastElements>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRefMaybeGrowFastElements::with_5_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
                copy_for_deferred(compilation_info, args_5),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_32_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_33 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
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
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
                copy_for_deferred_mut(compilation_info, args_5),
                copy_for_deferred_mut(compilation_info, args_6),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_33_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_34 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow)>,
        args: ZoneLabelRef,
        args_2: Register,
        args_3: Register,
        args_4: Ptr<Int32ModulusWithOverflow>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::with_4_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred(compilation_info, args_4),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_34_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_35 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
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
            args: tuple_4::with_4_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_35_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_36 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>,
        args: ZoneLabelRef,
        args_2: Register,
        args_3: Ptr<Int32DivideWithOverflow>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::with_3_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred(compilation_info, args_3),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_36_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_37 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>,
        args: ZoneLabelRef,
        args_2: Register,
        args_3: Ptr<Int32ModulusWithOverflow>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::with_3_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred(compilation_info, args_3),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_37_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_38 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>,
        args: ZoneLabelRef,
        args_2: Ptr<CheckedInternalizedString>,
        args_3: Register,
        args_4: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::with_4_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_38_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_39 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>,
        args: ZoneLabelRef,
        args_2: Ptr<FunctionEntryStackCheck>,
        args_3: Builtin,
        args_4: i32,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple_4::with_4_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_copy(compilation_info, args_4),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_39_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_40 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)>,
        args: ZoneLabelRef,
        args_2: Ptr<LoadDictionaryField>,
        args_3: Register,
        args_4: Register,
        args_5: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRefRegister::with_5_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
                copy_for_deferred_mut(compilation_info, args_5),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_40_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_41 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>,
        args: ZoneLabelRef,
        args_2: Ptr<HandleNoHeapWritesInterrupt>,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRef::new(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred(compilation_info, args_2),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_41_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_42 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
        args: ZoneLabelRef,
        args_2: Ptr<Node>,
        args_3: ReduceInterruptBudgetType,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::with_3_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_42_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_43 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
        args: ZoneLabelRef,
        args_2: Ptr<ReduceInterruptBudgetForLoop>,
        args_3: Register,
        args_4: Register,
        args_5: FeedbackSlot,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: TupleZoneLabelRefFeedbackSlot::with_5_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
                copy_for_deferred_mut(compilation_info, args_4),
                copy_for_deferred_mut(compilation_info, args_5),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_43_VTABLE));
        this
    }
}

impl DeferredCodeInfoImplFn_44 {
    #[inline]
    pub unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>,
        args: ZoneLabelRef,
        args_2: ZoneLabelRef,
        args_3: Register,
    ) -> Self {
        let mut this = Self {
            base: DeferredCodeInfo::new(),
            function,
            args: tuple::with_3_values_0(
                copy_for_deferred_mut(compilation_info, args),
                copy_for_deferred_mut(compilation_info, args_2),
                copy_for_deferred_mut(compilation_info, args_3),
            ),
            deferred_scratch,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(DEFERRED_CODE_INFO_IMPL_FN_44_VTABLE));
        this
    }
}

impl<Function: Copy, T: Copy, U: Copy> DeferredCodeInfoImpl<Function, T, U> {
    #[inline]
    pub unsafe fn generate<V: Copy, W: Copy, X: Copy>(&self, masm: Ptr<MaglevAssembler>)
    where
        Option<T>: Apply<V, Ptr<Option<T>>, V, 0, 0, 0, 0, 0, 0, (), 0, 0, 0, 0>,
        Ptr<tuple_1<Ptr<MaglevAssembler>>>: TupleCat<U, V, tuple_1<Ptr<MaglevAssembler>>, U, W, X>,
    {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct_with_saved_data(masm, self.deferred_scratch.p()));
        <Option<T> as Apply<V, Ptr<Option<T>>, V, 0, 0, 0, 0, 0, 0, (), 0, 0, 0, 0>>::apply(
            self.function,
            Ptr::to(&mut <Ptr<tuple_1<Ptr<MaglevAssembler>>> as TupleCat<
                U,
                V,
                tuple_1<Ptr<MaglevAssembler>>,
                U,
                W,
                X,
            >>::tuple_cat(
                Ptr::to(&mut make_tuple_with_arg::<Ptr<Ptr<MaglevAssembler>>, _, tuple_1<Ptr<MaglevAssembler>>>(masm)),
                self.args.p(),
            )),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCodeInfoImplVtable<Function, T, U> {
    pub generate: unsafe fn(*mut DeferredCodeInfoImpl<Function, T, U>, *mut MaglevAssembler),
    pub _of: PhantomData<Function>,
}

pub type DeferredCodeInfoImplVtableGenerateCodeClosure = DeferredCodeInfoImplVtable<
    GenerateCodeClosure,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize),
    tuple_4<XMMRegister, XMMRegister, XMMRegister, ZoneLabelRef>,
>;

pub static DEFERRED_CODE_INFO_IMPL_GENERATE_CODE_CLOSURE_VTABLE: rt::Const<(
    rt::VTable<DeferredCodeInfoImplVtableGenerateCodeClosure>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeferredCodeInfoImplVtableGenerateCodeClosure {
        generate: |p0, p1| unsafe {
            (*p0).generate::<TupleMaglevAssemblerZoneLabelRefXMMRegister, (), ()>(Ptr::new(p1))
        },
        _of: PhantomData,
    },
},));

pub type DeferredCodeInfoImplVtableFn = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>,
    unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize),
    TupleObjectConversionRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn {
            generate: |p0, p1| unsafe { (*p0).generate::<TupleMaglevAssemblerToNumberOrNumeric, (), ()>(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_2 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
    TupleRegisterRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_2_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_2 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerRegisterStoreContextSlotWithWriteBarrier, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_3 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize),
    TupleRegisterRegisterSnapshot,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_3_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_3>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_3 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerRegisterSnapshotRegister, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_4 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber),
    TupleRegisterZoneLabelRef,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_4_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_4>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_4 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerZoneLabelRefRegister, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_5 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize),
    tuple_4<Register, Register, Ptr<LoadContextSlot>, ZoneLabelRef>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_5_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_5>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_5 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerZoneLabelRefLoadContextSlot, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_6 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16),
    TupleRegisterMapRef,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_6_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_6>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_6 {
            generate: |p0, p1| unsafe { (*p0).generate::<TupleMaglevAssemblerMapRef, (), ()>(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_7 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex),
    tuple_4<Register, Register, ZoneLabelRef, Ptr<CheckedObjectToIndex>>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_7_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_7>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_7 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerCheckedObjectToIndex, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_8 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber),
    tuple_4<Register, Register, ZoneLabelRef, Ptr<IntPtrToNumber>>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_8_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_8>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_8 {
            generate: |p0, p1| unsafe { (*p0).generate::<TupleMaglevAssemblerIntPtrToNumber, (), ()>(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_9 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber),
    tuple_4<Register, Register, ZoneLabelRef, Ptr<Uint32ToNumber>>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_9_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_9>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_9 {
            generate: |p0, p1| unsafe { (*p0).generate::<TupleMaglevAssemblerUint32ToNumber, (), ()>(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_10 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize),
    tuple_4<Register, Register, ZoneLabelRef, ZoneLabelRef>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_10_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_10>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_10 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerZoneLabelRefZoneLabelRef, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_11 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
    unsafe fn(*mut MaglevAssembler, u8, usize),
    crate::src::copies::lib::tuple::TupleRegisterZoneLabelRef,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_11_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_11>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_11 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<tuple<Ptr<MaglevAssembler>, Register, ZoneLabelRef>, __integer_sequence_0, __integer_sequence_2>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_12 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
    unsafe fn(*mut MaglevAssembler, u8, usize, usize),
    tuple<Register, ZoneLabelRef, ZoneLabelRef>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_12_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_12>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_12 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<tuple_4<Ptr<MaglevAssembler>, Register, ZoneLabelRef, ZoneLabelRef>, (), ()>(Ptr::new(
                    p1,
                ))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_13 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize),
    tuple<XMMRegister, Register, ZoneLabelRef>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_13_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_13>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_13 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<tuple_4<Ptr<MaglevAssembler>, XMMRegister, Register, ZoneLabelRef>, (), ()>(Ptr::new(
                    p1,
                ))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_14 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
    unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize),
    tuple_4<XMMRegister, Register, ZoneLabelRef, ZoneLabelRef>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_14_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_14>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_14 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerZoneLabelRefZoneLabelRef_2, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_15 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>,
    unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8),
    TupleBuiltinStringPrototypeCharCodeOrCodePointAtModeRegisterSnapshot,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_15_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_15>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_15 {
            generate: |p0, p1| unsafe { (*p0).generate::<TupleMaglevAssemblerRegisterRegister, (), ()>(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_16 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>,
    unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult),
    tuple_1<Ptr<CheckDerivedConstructResult>>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_16_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_16>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_16 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<tuple_2<Ptr<MaglevAssembler>, Ptr<CheckDerivedConstructResult>>, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_17 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>,
    unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8),
    tuple<Ptr<CheckValueEqualsString>, ZoneLabelRef, DeoptimizeReason>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_17_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_17>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_17 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<tuple_4<Ptr<MaglevAssembler>, Ptr<CheckValueEqualsString>, ZoneLabelRef, DeoptimizeReason>, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_18 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize),
    TupleRegisterSnapshotZoneLabelRefI32,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_18_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_18>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_18 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerI32RegisterSnapshot, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_19 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize),
    TupleRegisterSnapshotZoneLabelRefRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_19_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_19>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_19 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerRegisterZoneLabelRef, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_20 = DeferredCodeInfoImplVtable<
    Option<
        unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    >,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    TupleRegisterSnapshotRegisterRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_20_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_20>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_20 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerRegisterRegister_2, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_21 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt),
    tuple<RegisterSnapshot, MapCompare, Ptr<CheckMapsWithMigrationAndDeopt>>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_21_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_21>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_21 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<tuple_4<Ptr<MaglevAssembler>, RegisterSnapshot, MapCompare, Ptr<CheckMapsWithMigrationAndDeopt>>, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_22 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8),
    TupleRegisterSnapshotRegisterZoneLabelRef,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_22_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_22>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_22 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerRegisterRegister_3, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_23 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded),
    TupleRegisterSnapshotMigrateMapIfNeeded,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_23_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_23>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_23 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerRegisterMigrateMapIfNeeded, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_24 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration)>,
    unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration),
    tuple_4<RegisterSnapshot, ZoneLabelRef, MapCompare, Ptr<CheckMapsWithMigration>>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_24_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_24>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_24 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerCheckMapsWithMigration, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_25 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>,
    unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable),
    tuple_1<Ptr<ThrowIfNotCallable>>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_25_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_25>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_25 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<tuple_2<Ptr<MaglevAssembler>, Ptr<ThrowIfNotCallable>>, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_26 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>,
    unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor),
    tuple_1<Ptr<ThrowIfNotSuperConstructor>>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_26_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_26>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_26 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<tuple_2<Ptr<MaglevAssembler>, Ptr<ThrowIfNotSuperConstructor>>, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_27 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>,
    unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole),
    tuple_1<Ptr<ThrowReferenceErrorIfTdzHole>>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_27_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_27>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_27 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<tuple_2<Ptr<MaglevAssembler>, Ptr<ThrowReferenceErrorIfTdzHole>>, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_28 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>,
    unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole),
    tuple_1<Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_28_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_28>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_28 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<tuple_2<Ptr<MaglevAssembler>, Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>>, (), ()>(
                    Ptr::new(p1),
                )
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_29 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>,
    unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole),
    tuple_1<Ptr<ThrowSuperNotCalledIfTdzHole>>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_29_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_29>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_29 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<tuple_2<Ptr<MaglevAssembler>, Ptr<ThrowSuperNotCalledIfTdzHole>>, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_30 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>,
    unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag),
    TupleZoneLabelRefRegisterSnapshotI32,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_30_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_30>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_30 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerRegisterRegisterSnapshot, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_31 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>,
    unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32),
    TupleZoneLabelRefRegisterSnapshotI32_2,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_31_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_31>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_31 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerRegisterRegisterSnapshot_2, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_32 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements)>,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements),
    TupleZoneLabelRefMaybeGrowFastElements,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_32_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_32 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerRegisterMaybeGrowFastElements, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_33 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32),
    TupleZoneLabelRefRegisterSnapshotRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_33_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_33>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_33 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerRegisterRegisterSnapshot_3, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_34 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow)>,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow),
    tuple_4<ZoneLabelRef, Register, Register, Ptr<Int32ModulusWithOverflow>>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_34_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_34>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_34 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerInt32ModulusWithOverflow, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_35 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>,
    unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot),
    tuple_4<ZoneLabelRef, Register, Register, RegisterSnapshot>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_35_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_35>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_35 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerRegisterSnapshotZoneLabelRef, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_36 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>,
    unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow),
    tuple<ZoneLabelRef, Register, Ptr<Int32DivideWithOverflow>>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_36_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_36>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_36 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<tuple_4<Ptr<MaglevAssembler>, ZoneLabelRef, Register, Ptr<Int32DivideWithOverflow>>, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_37 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>,
    unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow),
    tuple<ZoneLabelRef, Register, Ptr<Int32ModulusWithOverflow>>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_37_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_37>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_37 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<tuple_4<Ptr<MaglevAssembler>, ZoneLabelRef, Register, Ptr<Int32ModulusWithOverflow>>, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_38 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8),
    tuple_4<ZoneLabelRef, Ptr<CheckedInternalizedString>, Register, Register>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_38_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_38>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_38 {
            generate: |p0, p1| unsafe { (*p0).generate::<TupleMaglevAssemblerRegister, (), ()>(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_39 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32),
    tuple_4<ZoneLabelRef, Ptr<FunctionEntryStackCheck>, Builtin, i32>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_39_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_39>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_39 {
            generate: |p0, p1| unsafe { (*p0).generate::<TupleMaglevAssemblerI32ZoneLabelRef, (), ()>(Ptr::new(p1)) },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_40 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8),
    TupleZoneLabelRefRegister,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_40_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_40>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_40 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerRegisterRegister_4, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_41 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut Node),
    TupleZoneLabelRef,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_41_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_41>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_41 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<tuple<Ptr<MaglevAssembler>, ZoneLabelRef, Ptr<Node>>, __integer_sequence_0, __integer_sequence_2>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_42 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32),
    tuple<ZoneLabelRef, Ptr<Node>, ReduceInterruptBudgetType>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_42_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_42>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_42 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<tuple_4<Ptr<MaglevAssembler>, ZoneLabelRef, Ptr<Node>, ReduceInterruptBudgetType>, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_43 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
    unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32),
    TupleZoneLabelRefFeedbackSlot,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_43_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_43>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_43 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<TupleMaglevAssemblerRegisterFeedbackSlot, (), ()>(Ptr::new(p1))
            },
            _of: PhantomData,
        },
    },));

pub type DeferredCodeInfoImplVtableFn_44 = DeferredCodeInfoImplVtable<
    Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>,
    unsafe fn(*mut MaglevAssembler, usize, usize, u8),
    tuple<ZoneLabelRef, ZoneLabelRef, Register>,
>;

pub static DEFERRED_CODE_INFO_IMPL_FN_44_VTABLE: rt::Const<(rt::VTable<DeferredCodeInfoImplVtableFn_44>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredCodeInfoImplVtableFn_44 {
            generate: |p0, p1| unsafe {
                (*p0).generate::<tuple_4<Ptr<MaglevAssembler>, ZoneLabelRef, ZoneLabelRef, Register>, (), ()>(Ptr::new(
                    p1,
                ))
            },
            _of: PhantomData,
        },
    },));

rt::forward!(DeferredCodeInfoImplFn as NewObjectConversion<i32, u8, u8, *mut ToNumberOrNumeric, usize, ObjectConversion, Register, Register, Ptr<ToNumberOrNumeric>, ZoneLabelRef, ObjectConversion, Ptr<Register>, Ptr<Register>, Ptr<ToNumberOrNumeric>, Ptr<ZoneLabelRef>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>, args: ObjectConversion, args_2: Register, args_3: Register, args_4: Ptr<ToNumberOrNumeric>, args_5: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_2 as New3Registers<u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, Register, Register, Ptr<StoreContextSlotWithWriteBarrier>, ZoneLabelRef, Ptr<Register>, Ptr<Register>, Ptr<StoreContextSlotWithWriteBarrier>, Ptr<ZoneLabelRef>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize)>, args: Register, args_2: Register, args_3: Register, args_4: Register, args_5: Ptr<StoreContextSlotWithWriteBarrier>, args_6: ZoneLabelRef, args_7: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_3 as NewObjectConversion<u8, u8, u8, RegisterSnapshot, usize, Register, Register, Register, RegisterSnapshot, ZoneLabelRef, Ptr<Register>, Ptr<Register>, Ptr<Register>, Ptr<RegisterSnapshot>, Ptr<ZoneLabelRef>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>, args: Register, args_2: Register, args_3: Register, args_4: RegisterSnapshot, args_5: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_4 as NewObjectConversion<u8, u8, u8, usize, *mut Int32ToNumber, Register, Register, Register, ZoneLabelRef, Ptr<Int32ToNumber>, Ptr<Register>, Ptr<Register>, Register, Ptr<ZoneLabelRef>, Ptr<Int32ToNumber>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber)>, args: Register, args_2: Register, args_3: Register, args_4: ZoneLabelRef, args_5: Ptr<Int32ToNumber>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_5 as New2Registers<u8, u8, *mut LoadContextSlot, usize, Register, Register, Ptr<LoadContextSlot>, ZoneLabelRef, Ptr<Register>, Ptr<Register>, Ptr<LoadContextSlot>, Ptr<ZoneLabelRef>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>, args: Register, args_2: Register, args_3: Ptr<LoadContextSlot>, args_4: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_6 as New3Registers<RegisterSnapshot, usize, bool, u16, RegisterSnapshot, MapRef, bool, optional_3<Register>, Ptr<RegisterSnapshot>, Ptr<MapRef>, Ptr<bool>, Ptr<optional_3<Register>>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>, args: Register, args_2: Register, args_3: RegisterSnapshot, args_4: MapRef, args_5: bool, args_6: ZoneLabelRef, args_7: optional_3<Register>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_7 as New2Registers<u8, u8, usize, *mut CheckedObjectToIndex, Register, Register, ZoneLabelRef, Ptr<CheckedObjectToIndex>, Ptr<Register>, Ptr<Register>, Ptr<ZoneLabelRef>, Ptr<CheckedObjectToIndex>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex)>, args: Register, args_2: Register, args_3: ZoneLabelRef, args_4: Ptr<CheckedObjectToIndex>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_8 as New2Registers<u8, u8, usize, *mut IntPtrToNumber, Register, Register, ZoneLabelRef, Ptr<IntPtrToNumber>, Ptr<Register>, Ptr<Register>, Ptr<ZoneLabelRef>, Ptr<IntPtrToNumber>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber)>, args: Register, args_2: Register, args_3: ZoneLabelRef, args_4: Ptr<IntPtrToNumber>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_9 as New2Registers<u8, u8, usize, *mut Uint32ToNumber, Register, Register, ZoneLabelRef, Ptr<Uint32ToNumber>, Ptr<Register>, Ptr<Register>, Ptr<ZoneLabelRef>, Ptr<Uint32ToNumber>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber)>, args: Register, args_2: Register, args_3: ZoneLabelRef, args_4: Ptr<Uint32ToNumber>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_10 as New2Registers<u8, u8, usize, usize, Register, Register, ZoneLabelRef, ZoneLabelRef, Ptr<Register>, Ptr<Register>, Ptr<ZoneLabelRef>, Ptr<ZoneLabelRef>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>, args: Register, args_2: Register, args_3: ZoneLabelRef, args_4: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_11 as NewRegister<u8, usize, Register, ZoneLabelRef, Ptr<Register>, Ptr<ZoneLabelRef>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, usize)>, args: Register, args_2: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_12 as NewRegisterWithArgs<u8, usize, usize, Register, ZoneLabelRef, ZoneLabelRef, Ptr<Register>, Ptr<ZoneLabelRef>, Ptr<ZoneLabelRef>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>, args: Register, args_2: ZoneLabelRef, args_3: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_13 as NewRegisterWithArgs<u8, u8, usize, XMMRegister, Register, ZoneLabelRef, Ptr<XMMRegister>, Ptr<Register>, Ptr<ZoneLabelRef>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>, args: XMMRegister, args_2: Register, args_3: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_14 as New2Registers<u8, u8, usize, usize, XMMRegister, Register, ZoneLabelRef, ZoneLabelRef, Ptr<XMMRegister>, Ptr<Register>, Ptr<ZoneLabelRef>, Ptr<ZoneLabelRef>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>, args: XMMRegister, args_2: Register, args_3: ZoneLabelRef, args_4: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_15 as NewBuiltinStringPrototypeCharCodeOrCodePointAtMode<u32, RegisterSnapshot, usize, u8, u8, BuiltinStringPrototypeCharCodeOrCodePointAtMode, RegisterSnapshot, ZoneLabelRef, Register, Register, Ptr<BuiltinStringPrototypeCharCodeOrCodePointAtMode>, Ptr<RegisterSnapshot>, Ptr<ZoneLabelRef>, Ptr<Register>, Ptr<Register>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>, args: BuiltinStringPrototypeCharCodeOrCodePointAtMode, args_2: RegisterSnapshot, args_3: ZoneLabelRef, args_4: Register, args_5: Register, args_6: Register) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_16 as New<CheckDerivedConstructResult>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>, args: Ptr<CheckDerivedConstructResult>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_17 as NewRegisterWithArgs<*mut CheckValueEqualsString, usize, u8, Ptr<CheckValueEqualsString>, ZoneLabelRef, DeoptimizeReason, Ptr<CheckValueEqualsString>, Ptr<ZoneLabelRef>, DeoptimizeReason>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>, args: Ptr<CheckValueEqualsString>, args_2: ZoneLabelRef, args_3: DeoptimizeReason) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_18 as NewObjectConversion<RegisterSnapshot, u8, Builtin, i32, usize, RegisterSnapshot, Register, Builtin, i32, ZoneLabelRef, Ptr<RegisterSnapshot>, Ptr<Register>, Builtin, Ptr<i32>, Ptr<ZoneLabelRef>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>, args: RegisterSnapshot, args_2: Register, args_3: Builtin, args_4: i32, args_5: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_19 as NewObjectConversion<RegisterSnapshot, u8, Builtin, u8, usize, RegisterSnapshot, Register, Builtin, Register, ZoneLabelRef, Ptr<RegisterSnapshot>, Ptr<Register>, Builtin, Ptr<Register>, Ptr<ZoneLabelRef>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>, args: RegisterSnapshot, args_2: Register, args_3: Builtin, args_4: Register, args_5: ZoneLabelRef) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_22 as NewObjectConversion<RegisterSnapshot, usize, u8, u8, u8, RegisterSnapshot, ZoneLabelRef, Register, Register, Register, Ptr<RegisterSnapshot>, Ptr<ZoneLabelRef>, Ptr<Register>, Ptr<Register>, Ptr<Register>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>, args: RegisterSnapshot, args_2: ZoneLabelRef, args_3: Register, args_4: Register, args_5: Register) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_23 as NewObjectConversion<RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded, RegisterSnapshot, ZoneLabelRef, Register, Register, Ptr<MigrateMapIfNeeded>, Ptr<RegisterSnapshot>, Ptr<ZoneLabelRef>, Ptr<Register>, Ptr<Register>, Ptr<MigrateMapIfNeeded>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>, args: RegisterSnapshot, args_2: ZoneLabelRef, args_3: Register, args_4: Register, args_5: Ptr<MigrateMapIfNeeded>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_25 as New<ThrowIfNotCallable>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>, args: Ptr<ThrowIfNotCallable>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_26 as New<ThrowIfNotSuperConstructor>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>, args: Ptr<ThrowIfNotSuperConstructor>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_27 as New<ThrowReferenceErrorIfTdzHole>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>, args: Ptr<ThrowReferenceErrorIfTdzHole>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_28 as New<ThrowSuperAlreadyCalledIfNotTdzHole>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>, args: Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_29 as New<ThrowSuperNotCalledIfTdzHole>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>, args: Ptr<ThrowSuperNotCalledIfTdzHole>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_30 as NewBuiltinStringPrototypeCharCodeOrCodePointAtMode<usize, u8, i32, RegisterSnapshot, TrustedPointerTag, ZoneLabelRef, Register, i32, RegisterSnapshot, TrustedPointerTag, Ptr<ZoneLabelRef>, Ptr<Register>, Ptr<i32>, Ptr<RegisterSnapshot>, Ptr<TrustedPointerTag>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>, args: ZoneLabelRef, args_2: Register, args_3: i32, args_4: Register, args_5: RegisterSnapshot, args_6: TrustedPointerTag) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_31 as NewBuiltinStringPrototypeCharCodeOrCodePointAtMode<usize, u8, i32, RegisterSnapshot, u32, ZoneLabelRef, Register, i32, RegisterSnapshot, ValueIsCompressed, Ptr<ZoneLabelRef>, Ptr<Register>, Ptr<i32>, Ptr<RegisterSnapshot>, Ptr<ValueIsCompressed>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>, args: ZoneLabelRef, args_2: Register, args_3: i32, args_4: Register, args_5: RegisterSnapshot, args_6: ValueIsCompressed) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_32 as NewObjectConversion<usize, u8, u8, u8, *mut MaybeGrowFastElements, ZoneLabelRef, Register, Register, Register, Ptr<MaybeGrowFastElements>, Ptr<ZoneLabelRef>, Ptr<Register>, Ptr<Register>, Ptr<Register>, Ptr<MaybeGrowFastElements>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements)>, args: ZoneLabelRef, args_2: Register, args_3: Register, args_4: Register, args_5: Ptr<MaybeGrowFastElements>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_33 as NewBuiltinStringPrototypeCharCodeOrCodePointAtMode<usize, u8, u8, RegisterSnapshot, u32, ZoneLabelRef, Register, Register, RegisterSnapshot, ValueIsCompressed, Ptr<ZoneLabelRef>, Ptr<Register>, Ptr<Register>, Ptr<RegisterSnapshot>, Ptr<ValueIsCompressed>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>, args: ZoneLabelRef, args_2: Register, args_3: Register, args_4: Register, args_5: RegisterSnapshot, args_6: ValueIsCompressed) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_34 as New2Registers<usize, u8, u8, *mut Int32ModulusWithOverflow, ZoneLabelRef, Register, Register, Ptr<Int32ModulusWithOverflow>, Ptr<ZoneLabelRef>, Ptr<Register>, Ptr<Register>, Ptr<Int32ModulusWithOverflow>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow)>, args: ZoneLabelRef, args_2: Register, args_3: Register, args_4: Ptr<Int32ModulusWithOverflow>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_35 as New2Registers<usize, u8, u8, RegisterSnapshot, ZoneLabelRef, Register, Register, RegisterSnapshot, Ptr<ZoneLabelRef>, Ptr<Register>, Ptr<Register>, Ptr<RegisterSnapshot>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>, args: ZoneLabelRef, args_2: Register, args_3: Register, args_4: RegisterSnapshot) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_36 as NewRegisterWithArgs<usize, u8, *mut Int32DivideWithOverflow, ZoneLabelRef, Register, Ptr<Int32DivideWithOverflow>, Ptr<ZoneLabelRef>, Ptr<Register>, Ptr<Int32DivideWithOverflow>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>, args: ZoneLabelRef, args_2: Register, args_3: Ptr<Int32DivideWithOverflow>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_37 as NewRegisterWithArgs<usize, u8, *mut Int32ModulusWithOverflow, ZoneLabelRef, Register, Ptr<Int32ModulusWithOverflow>, Ptr<ZoneLabelRef>, Ptr<Register>, Ptr<Int32ModulusWithOverflow>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>, args: ZoneLabelRef, args_2: Register, args_3: Ptr<Int32ModulusWithOverflow>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_38 as New2Registers<usize, *mut CheckedInternalizedString, u8, u8, ZoneLabelRef, Ptr<CheckedInternalizedString>, Register, Register, Ptr<ZoneLabelRef>, Ptr<CheckedInternalizedString>, Ptr<Register>, Ptr<Register>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>, args: ZoneLabelRef, args_2: Ptr<CheckedInternalizedString>, args_3: Register, args_4: Register) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_39 as New2Registers<usize, *mut FunctionEntryStackCheck, Builtin, i32, ZoneLabelRef, Ptr<FunctionEntryStackCheck>, Builtin, i32, Ptr<ZoneLabelRef>, Ptr<FunctionEntryStackCheck>, Ptr<Builtin>, Ptr<i32>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>, args: ZoneLabelRef, args_2: Ptr<FunctionEntryStackCheck>, args_3: Builtin, args_4: i32) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_40 as NewObjectConversion<usize, *mut LoadDictionaryField, u8, u8, u8, ZoneLabelRef, Ptr<LoadDictionaryField>, Register, Register, Register, Ptr<ZoneLabelRef>, Ptr<LoadDictionaryField>, Ptr<Register>, Ptr<Register>, Ptr<Register>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)>, args: ZoneLabelRef, args_2: Ptr<LoadDictionaryField>, args_3: Register, args_4: Register, args_5: Register) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_41 as NewRegister<usize, *mut Node, ZoneLabelRef, Ptr<HandleNoHeapWritesInterrupt>, Ptr<ZoneLabelRef>, Ptr<HandleNoHeapWritesInterrupt>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>, args: ZoneLabelRef, args_2: Ptr<HandleNoHeapWritesInterrupt>) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_42 as NewRegisterWithArgs<usize, *mut Node, i32, ZoneLabelRef, Ptr<Node>, ReduceInterruptBudgetType, Ptr<ZoneLabelRef>, Ptr<Ptr<Node>>, Ptr<ReduceInterruptBudgetType>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>, args: ZoneLabelRef, args_2: Ptr<Node>, args_3: ReduceInterruptBudgetType) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_43 as NewObjectConversion<usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32, ZoneLabelRef, Ptr<ReduceInterruptBudgetForLoop>, Register, Register, FeedbackSlot, Ptr<ZoneLabelRef>, Ptr<Ptr<ReduceInterruptBudgetForLoop>>, Ptr<Register>, Ptr<Register>, Ptr<FeedbackSlot>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>, args: ZoneLabelRef, args_2: Ptr<ReduceInterruptBudgetForLoop>, args_3: Register, args_4: Register, args_5: FeedbackSlot) -> Self = Self::new);
rt::forward!(DeferredCodeInfoImplFn_44 as NewRegisterWithArgs<usize, usize, u8, ZoneLabelRef, ZoneLabelRef, Register, Ptr<ZoneLabelRef>, Ptr<ZoneLabelRef>, Ptr<Register>>: new(compilation_info: Ptr<MaglevCompilationInfo>, deferred_scratch: TemporaryRegisterScopeSavedData, function: Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>, args: ZoneLabelRef, args_2: ZoneLabelRef, args_3: Register) -> Self = Self::new);

pub trait Apply<
    T,
    _Fn,
    _Tuple,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: u8,
    const N2_2: u8,
    U,
    const N2_3: i32,
    const N2_4: i32,
    const N2_5: i32,
    const N2_6: i32,
>: Sized
{
    unsafe fn apply(__f: Self, __t: Ptr<T>);
}

pub trait NewObjectConversion<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, InArgs0, InArgs1, InArgs2, InArgs3, InArgs4>:
    Sized
{
    unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, T, U, V, W, X)>,
        args: Y,
        args_2: Z,
        args_3: T2,
        args_4: T2_2,
        args_5: T2_3,
    ) -> Self;
}

pub trait New3Registers<T, U, V, W, X, Y, Z, T2, InArgs2, InArgs3, InArgs4, InArgs6>: Sized {
    unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, u8, u8, T, U, V, usize, W)>,
        args: Register,
        args_2: Register,
        args_3: X,
        args_4: Y,
        args_5: Z,
        args_6: ZoneLabelRef,
        args_7: T2,
    ) -> Self;
}

pub trait New2Registers<T, U, V, W, X, Y, Z, T2, InArgs0, InArgs1, InArgs2, InArgs3>: Sized {
    unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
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
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, T, U)>,
        args: V,
        args_2: W,
    ) -> Self;
}

pub trait NewRegisterWithArgs<T, U, V, W, X, Y, InArgs0, InArgs1, InArgs2>: Sized {
    unsafe fn new(
        compilation_info: Ptr<MaglevCompilationInfo>,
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
        compilation_info: Ptr<MaglevCompilationInfo>,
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
        compilation_info: Ptr<MaglevCompilationInfo>,
        deferred_scratch: TemporaryRegisterScopeSavedData,
        function: Option<unsafe fn(*mut MaglevAssembler, *mut T)>,
        args: Ptr<T>,
    ) -> Self;
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn make_deferred_code_xmm_register(
        &self,
        deferred_code_gen: GenerateCodeClosure,
        args: Ptr<XMMRegister>,
        args_2: Ptr<XMMRegister>,
        args_3: Ptr<XMMRegister>,
        args_4: Ptr<ZoneLabelRef>,
    ) -> Ptr<Label> {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(self.p()));
        let deferred_code = self.compilation_info().zone().make(DeferredCodeInfoImplGenerateCodeClosure::new(
            self.compilation_info(),
            scratch_scope.copy_for_defer(),
            deferred_code_gen.to_fn(),
            *args,
            *args_2,
            *args_3,
            *args_4,
        ));
        self.code_gen_state().push_deferred_code(deferred_code.cast());
        deferred_code.deferred_code_label.p()
    }

    #[inline]
    pub unsafe fn make_deferred_code_register_2(
        &self,
        deferred_code_gen: Option<
            unsafe fn(*mut Self, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
        >,
        args: Ptr<RegisterSnapshot>,
        args_2: Ptr<Register>,
        args_3: Ptr<Register>,
        args_4: Ptr<Register>,
        args_5: Ptr<Register>,
        args_6: Ptr<Register>,
        args_7: Ptr<Ptr<HasInPrototypeChain>>,
        args_8: Ptr<ZoneLabelRef>,
        args_9: Ptr<ZoneLabelRef>,
    ) -> Ptr<Label> {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(self.p()));
        let deferred_code = self.compilation_info().zone().make(DeferredCodeInfoImplFn_20::new(
            self.compilation_info(),
            scratch_scope.copy_for_defer(),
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
        ));
        self.code_gen_state().push_deferred_code(deferred_code.cast());
        deferred_code.deferred_code_label.p()
    }

    #[inline]
    pub unsafe fn make_deferred_code_check_maps_with_migration_and_deopt(
        &self,
        deferred_code_gen: Option<
            unsafe fn(*mut Self, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt),
        >,
        args: Ptr<RegisterSnapshot>,
        args_2: Ptr<MapCompare>,
        args_3: Ptr<Ptr<CheckMapsWithMigrationAndDeopt>>,
    ) -> Ptr<Label> {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(self.p()));
        let deferred_code = self.compilation_info().zone().make(DeferredCodeInfoImplFn_21::new(
            self.compilation_info(),
            scratch_scope.copy_for_defer(),
            deferred_code_gen,
            *args,
            args_2,
            *args_3,
        ));
        self.code_gen_state().push_deferred_code(deferred_code.cast());
        deferred_code.deferred_code_label.p()
    }

    #[inline]
    pub unsafe fn make_deferred_code_map_compare(
        &self,
        deferred_code_gen: Option<
            unsafe fn(*mut Self, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration),
        >,
        args: Ptr<RegisterSnapshot>,
        args_2: Ptr<ZoneLabelRef>,
        args_3: Ptr<MapCompare>,
        args_4: Ptr<Ptr<CheckMapsWithMigration>>,
    ) -> Ptr<Label> {
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(self.p()));
        let deferred_code = self.compilation_info().zone().make(DeferredCodeInfoImplFn_24::new(
            self.compilation_info(),
            scratch_scope.copy_for_defer(),
            deferred_code_gen,
            *args,
            *args_2,
            args_3,
            *args_4,
        ));
        self.code_gen_state().push_deferred_code(deferred_code.cast());
        deferred_code.deferred_code_label.p()
    }

    #[inline]
    pub unsafe fn jump_to_deferred_if_store_context_slot_with_write_barrier(
        &self,
        cond: Condition,
        deferred_code_gen: Option<
            unsafe fn(*mut Self, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
        >,
        args: Ptr<Register>,
        args_2: Ptr<Register>,
        args_3: Ptr<Register>,
        args_4: Ptr<Register>,
        args_5: Ptr<Ptr<StoreContextSlotWithWriteBarrier>>,
        args_6: Ptr<ZoneLabelRef>,
        args_7: Ptr<ZoneLabelRef>,
    ) {
        if FlagValues::CODE_COMMENTS.to_value() {
            self.record_comment(
                string_view::of(c"-- Jump to deferred code"),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_266_VALUE.p() }),
            );
        }
        self.jump_if(cond, self.make_deferred_code_register::<u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, _, _, _, _, StoreContextSlotWithWriteBarrier>(deferred_code_gen, args, args_2, args_3, args_4, args_5, args_6, args_7), LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn jump_to_deferred_if_register(
        &self,
        cond: Condition,
        deferred_code_gen: Option<
            unsafe fn(*mut Self, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
        >,
        args: Ptr<RegisterSnapshot>,
        args_2: Ptr<Register>,
        args_3: Ptr<Register>,
        args_4: Ptr<Register>,
        args_5: Ptr<Register>,
        args_6: Ptr<Register>,
        args_7: Ptr<Ptr<HasInPrototypeChain>>,
        args_8: Ptr<ZoneLabelRef>,
        args_9: Ptr<ZoneLabelRef>,
    ) {
        if FlagValues::CODE_COMMENTS.to_value() {
            self.record_comment(
                string_view::of(c"-- Jump to deferred code"),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_485_VALUE.p() }),
            );
        }
        self.jump_if(
            cond,
            self.make_deferred_code_register_2(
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

pub trait JumpToDeferredIfValue_3<Args0, Args1, Args2, Args3, Args4>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait JumpToDeferredIfValue_2<Args0, Args1, Args2, Args3>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait JumpToDeferredIfValue<Args0, Args1, Args2>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait JumpToDeferredIfValue_4<Args0>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[inline]
pub unsafe fn allocate_slow<T: Copy>(
    masm: Ptr<MaglevAssembler>,
    register_snapshot: RegisterSnapshot,
    object: Register,
    builtin: Builtin,
    size_in_bytes: T,
    done: ZoneLabelRef,
) where
    MaglevAssembler: Move<Register, T>,
{
    // Remove {object} from snapshot, since it is the returned allocated
    // HeapObject.
    register_snapshot.live_registers.clear(object);
    register_snapshot.live_tagged_registers.clear(object);
    {
        rt::scoped!(
            SaveRegisterStateForCall,
            save_register_state = SaveRegisterStateForCall::new(masm, register_snapshot)
        );
        <MaglevAssembler as Move<Register, T>>::move_(
            &masm,
            StaticCallInterfaceDescriptor::<AllocateDescriptor>::get_register_parameter_i32_5(
                AllocateDescriptorParameterIndices::RequestedSize as i32,
            ),
            size_in_bytes,
        );
        masm.call_builtin(builtin);
        save_register_state.define_safepoint();
        masm.move_2_registers(object, RETURN_REGISTER0);
    }
    masm.jump(done.deref(), LabelDistance::Far);
}

pub unsafe fn allocate_slow_plain_i32(
    p0: *mut MaglevAssembler,
    p1: RegisterSnapshot,
    p2: u8,
    p3: Builtin,
    p4: i32,
    p5: usize,
) {
    allocate_slow(Ptr::new(p0), p1, rt::same_bytes(p2), p3, p4, rt::same_bytes(p5))
}

pub unsafe fn allocate_slow_plain_register(
    p0: *mut MaglevAssembler,
    p1: RegisterSnapshot,
    p2: u8,
    p3: Builtin,
    p4: u8,
    p5: usize,
) {
    allocate_slow::<Register>(Ptr::new(p0), p1, rt::same_bytes(p2), p3, rt::same_bytes(p4), rt::same_bytes(p5))
}

pub trait Move<T, U>: Sized {
    unsafe fn move_(&self, dst: T, src: U);
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn assert_context_cell_state(&self, cell: Register, state: ContextCellState, condition: Condition) {
        if !FlagValues::SLOW_DEBUG_CODE.to_value() {
            return;
        }
        rt::object!(temps = TemporaryRegisterScope::construct(self.p()));
        let scratch = temps.acquire_scratch();
        self.load_context_cell_state(scratch, cell);
        self.compare_int32_and_assert_i32(scratch, state as i32, condition, AbortReason::UnexpectedValue);
    }

    #[inline]
    pub unsafe fn load_context_cell_tagged_value(&self, value: Register, cell: Register) {
        const { assert!(ContextCellState::Const as i32 == 0) };
        const { assert!(ContextCellState::Smi as i32 == 1) };
        self.assert_context_cell_state(cell, ContextCellState::Smi, Condition::LESS_THAN_EQUAL);
        self.load_tagged_field_register(value, cell, offset_of!(ContextCell, tagged_value) as i32);
    }

    /// Whether {value} is a constant that {StoreTaggedFieldNoWriteBarrier} can
    /// store as an immediate, without materializing it in a register.
    #[inline]
    pub unsafe fn can_store_tagged_constant(value: Ptr<ValueNode>) -> bool {
        if !Self::SUPPORTS_STORE_TAGGED_CONSTANT {
            return false;
        }
        match value.opcode() {
            Opcode::SmiConstant | Opcode::HeapConstant => true,
            Opcode::RootConstant => MacroAssemblerBase::can_be_immediate((*value).cast_mut::<RootConstant>().index()),
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn compare_instance_type_and_jump_if(
        &self,
        map: Register,
        type_: InstanceType,
        cond: Condition,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.compare_instance_type(map, type_);
        self.jump_if(cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_map_with_root_and_emit_eager_deopt_if(
        &self,
        reg: Register,
        index: RootIndex,
        scratch: Register,
        cond: Condition,
        reason: DeoptimizeReason,
        node: Ptr<CheckNumber>,
    ) {
        self.compare_map_with_root(reg, index, scratch);
        self.emit_eager_deopt_if(cond, reason, node);
    }

    #[inline]
    pub unsafe fn compare_tagged_root_and_emit_eager_deopt_if(
        &self,
        reg: Register,
        index: RootIndex,
        cond: Condition,
        reason: DeoptimizeReason,
        node: Ptr<CheckNumber>,
    ) {
        self.compare_tagged_root(reg, index);
        self.emit_eager_deopt_if(cond, reason, node);
    }

    #[inline]
    pub unsafe fn compare_uint32_and_emit_eager_deopt_if(
        &self,
        reg: Register,
        imm: i32,
        cond: Condition,
        reason: DeoptimizeReason,
        node: Ptr<CheckUint32IsSmi>,
    ) {
        self.cmp(reg, imm);
        self.emit_eager_deopt_if(cond, reason, node);
    }

    #[inline]
    pub unsafe fn compare_int32_and_branch(
        &self,
        r1: Register,
        value: i32,
        cond: Condition,
        if_true: Ptr<BasicBlock>,
        if_false: Ptr<BasicBlock>,
        next_block: Ptr<BasicBlock>,
    ) {
        self.compare_int32_and_branch_label(
            r1,
            value,
            cond,
            if_true.label(),
            LabelDistance::Far,
            if_true == next_block,
            if_false.label(),
            LabelDistance::Far,
            if_false == next_block,
        );
    }

    #[inline]
    pub unsafe fn compare_int32_and_branch_register(
        &self,
        r1: Register,
        r2: Register,
        cond: Condition,
        if_true: Ptr<BasicBlock>,
        if_false: Ptr<BasicBlock>,
        next_block: Ptr<BasicBlock>,
    ) {
        self.compare_int32_and_branch_register_label(
            r1,
            r2,
            cond,
            if_true.label(),
            LabelDistance::Far,
            if_true == next_block,
            if_false.label(),
            LabelDistance::Far,
            if_false == next_block,
        );
    }

    #[inline]
    pub unsafe fn compare_int_ptr_and_branch(
        &self,
        r1: Register,
        value: i32,
        cond: Condition,
        if_true: Ptr<BasicBlock>,
        if_false: Ptr<BasicBlock>,
        next_block: Ptr<BasicBlock>,
    ) {
        self.compare_int_ptr_and_branch_label(
            r1,
            value,
            cond,
            if_true.label(),
            LabelDistance::Far,
            if_true == next_block,
            if_false.label(),
            LabelDistance::Far,
            if_false == next_block,
        );
    }

    #[inline]
    pub unsafe fn branch(
        &self,
        condition: Condition,
        if_true: Ptr<BasicBlock>,
        if_false: Ptr<BasicBlock>,
        next_block: Ptr<BasicBlock>,
    ) {
        self.branch_label(
            condition,
            if_true.label(),
            LabelDistance::Far,
            if_true == next_block,
            if_false.label(),
            LabelDistance::Far,
            if_false == next_block,
        );
    }

    #[inline]
    pub unsafe fn branch_label(
        &self,
        condition: Condition,
        if_true: Ptr<Label>,
        true_distance: LabelDistance,
        fallthrough_when_true: bool,
        if_false: Ptr<Label>,
        false_distance: LabelDistance,
        fallthrough_when_false: bool,
    ) {
        if fallthrough_when_false {
            if fallthrough_when_true {
                // If both paths are a fallthrough, do nothing.
                rt::dcheck!(if_true == if_false);
                return;
            }
            // Jump over the false block if true, otherwise fall through into it.
            self.jump_if(condition, if_true, true_distance);
        } else {
            // Jump to the false block if true.
            self.jump_if(negate_condition(condition), if_false, false_distance);
            // Jump to the true block if it's not the next block.
            if !fallthrough_when_true {
                self.jump(if_true, true_distance);
            }
        }
    }

    #[inline]
    pub unsafe fn load_tagged_field(&self, result: Register, operand: Operand) {
        MacroAssembler::load_tagged_field(self, result, operand);
    }

    #[inline]
    pub unsafe fn load_tagged_field_register(&self, result: Register, object: Register, offset: i32) {
        MacroAssembler::load_tagged_field(self, result, field_mem_operand(object, offset));
    }

    #[inline]
    pub unsafe fn load_and_untag_tagged_signed_field(&self, result: Register, object: Register, offset: i32) {
        self.smi_untag_field(result, field_mem_operand(object, offset));
    }

    #[inline]
    pub unsafe fn load_heap_number_or_oddball_value(&self, result: XMMRegister, object: Register) {
        const { assert!(offset_of!(HeapNumber, value) == offset_of!(Oddball, to_number_raw)) };
        self.load_heap_number_value(result, object);
    }
}

pub unsafe fn push_arguments_for_builtin<Descriptor: Copy, Args0: Copy, T: Copy, const N: i32>(
    mut masm: Ptr<MaglevAssembler>,
    mut args: T,
) where
    PushAllHelper<Args0>: PushWithMasm<Args0> + PushReverse<Args0>,
    Ptr<T>: GetBigint<Args0>,
{
    apply_move_3::<_, _, N, _>(
        Ptr::to(&mut PushArgumentsForBuiltinClosure::<Descriptor, Args0> { masm: masm.p(), _of: PhantomData }),
        args.p(),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushArgumentsForBuiltinClosure<Descriptor, Args0> {
    pub masm: Ptr<Ptr<MaglevAssembler>>,
    pub _of: PhantomData<(Descriptor, Args0)>,
}

impl<Descriptor: Copy, Args0: Copy> PushArgumentsForBuiltinClosure<Descriptor, Args0> {
    #[inline]
    pub unsafe fn call<const N: i32>(&self, stack_args: Args0)
    where
        PushAllHelper<Args0>: PushWithMasm<Args0> + PushReverse<Args0>,
    {
        if matches!(StackArgumentOrder::from_raw(N), StackArgumentOrder::DEFAULT) {
            (*self.masm).push::<_, PushAllHelper<Args0>>(stack_args);
        } else {
            (*self.masm).push_reverse(stack_args);
        }
    }
}

pub type PushArgumentsForBuiltinClosureConstructWithFeedbackDescriptor =
    PushArgumentsForBuiltinClosure<ConstructWithFeedbackDescriptor, transform_view<ArgsFromToClosure<3, Construct>>>;

pub trait TupleHead<T, const N: usize, U, V>: Sized {
    unsafe fn tuple_head(tpl: Self) -> T;
}

pub trait TupleDrop<T, const N: usize, U>: Sized {
    unsafe fn tuple_drop(tpl: Self) -> T;
}

pub trait TupleForEachWithIndex<Function, T>: Sized {
    unsafe fn tuple_for_each_with_index(tpl: Self, function: Ptr<Function>);
}

pub unsafe fn move_arguments_for_builtin_native_context<
    const BUILTIN: i32,
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    Args4: Copy,
    T: Copy,
>(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<Handle_2<NativeContext>>,
    args_2: Ptr<Args1>,
    args_3: Ptr<Args2>,
    args_4: Ptr<Args3>,
    args_5: Ptr<Args4>,
) where
    Ptr<tuple_4<Args1, Args2, Args3, Args4>>: TupleForEachWithIndexImpl<
            MoveArgumentsForBuiltinClosure<BUILTIN, Handle_2<NativeContext>, Args1, Args2, Args3, Args4>,
            Ptr<MoveArgumentsForBuiltinClosure<BUILTIN, Handle_2<NativeContext>, Args1, Args2, Args3, Args4>>,
            T,
        >,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_5::with_5_values_0(args, args_2, args_3, args_4, args_5);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_move(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = tuple_head_4(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_4::<_, _, _, _, _, T>(
        register_args.p(),
        Ptr::to(&mut MoveArgumentsForBuiltinClosure::<BUILTIN, Handle_2<NativeContext>, Args1, Args2, Args3, Args4> {
            masm: masm.p(),
            _of: PhantomData,
        }),
    );
    // Set the context last (to avoid clobbering).
    let context = get_mut_0_6(args_tuple.p());
    // DCHECK(!ClobberedBy(written_registers, context));
    // DCHECK(!ClobberedBy(written_double_registers, context));
    // DCHECK(MachineTypeMatches(MachineType::any_tagged(), context));
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    masm.move_register_heap_object(CallInterfaceDescriptor::context_register(), Handle_2::from_handle(*context));
}

pub unsafe fn move_arguments_for_builtin_native_context_2<const BUILTIN: i32, T: Copy>(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<Handle_2<NativeContext>>,
    args_2: Ptr<Input>,
    args_3: Ptr<Input>,
) where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple::with_3_values_0(args, args_2, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_tuple::<1, _, TupleInputInput>(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = tuple_head_2(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index::<_, _, T>(
        register_args.p(),
        Ptr::to(&mut MoveArgumentsForBuiltinClosure_2::<BUILTIN, Handle_2<NativeContext>, Input, Input> {
            masm: masm.p(),
            _of: PhantomData,
        }),
    );
    // Set the context last (to avoid clobbering).
    let context = get_mut_0_4(args_tuple.p());
    // DCHECK(!ClobberedBy(written_registers, context));
    // DCHECK(!ClobberedBy(written_double_registers, context));
    // DCHECK(MachineTypeMatches(MachineType::any_tagged(), context));
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    masm.move_register_heap_object(CallInterfaceDescriptor::context_register(), Handle_2::from_handle(*context));
}

pub unsafe fn move_arguments_for_builtin_native_context_3<const BUILTIN: i32, Args1: Copy, T: Copy, U: Copy, V: Copy>(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<Handle_2<NativeContext>>,
    args_2: Ptr<T>,
) where
    U: NewWithValue<T, Ptr<T>>,
    Ptr<U>: TupleSliceImpl<U, 0, ()>
        + TupleForEachWithIndexImpl_4<
            MoveArgumentsForBuiltinClosure_4<BUILTIN, Handle_2<NativeContext>, Args1>,
            Ptr<MoveArgumentsForBuiltinClosure_4<BUILTIN, Handle_2<NativeContext>, Args1>>,
            V,
        >,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_2::new_0(args, args_2);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        tuple_drop::<1, tuple_2<Ptr<Handle_2<NativeContext>>, Ptr<T>>, U, ()>(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = tuple_head::<_, U, ()>(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_2::<_, _, V>(
        register_args.p(),
        Ptr::to(&mut MoveArgumentsForBuiltinClosure_4::<BUILTIN, Handle_2<NativeContext>, Args1> {
            masm: masm.p(),
            _of: PhantomData,
        }),
    );
    // Set the context last (to avoid clobbering).
    let context = get_mut_0_2(args_tuple.p());
    // DCHECK(!ClobberedBy(written_registers, context));
    // DCHECK(!ClobberedBy(written_double_registers, context));
    // DCHECK(MachineTypeMatches(MachineType::any_tagged(), context));
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    masm.move_register_heap_object(CallInterfaceDescriptor::context_register(), Handle_2::from_handle(*context));
}

pub unsafe fn move_arguments_for_builtin_maglev_assembler_native_context<
    const BUILTIN: i32,
    Args1: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
>(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<Handle_2<NativeContext>>,
    args_2: Ptr<T>,
    args_3: Ptr<i32>,
    args_4: Ptr<Handle_2<U>>,
) where
    Ptr<tuple<T, i32, Handle_2<U>>>: TupleForEachWithIndexImpl_2<
            MoveArgumentsForBuiltinClosure_3<BUILTIN, Handle_2<NativeContext>, Args1, i32, Handle_2<U>>,
            Ptr<MoveArgumentsForBuiltinClosure_3<BUILTIN, Handle_2<NativeContext>, Args1, i32, Handle_2<U>>>,
            V,
        >,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_4::with_4_values_0(args, args_2, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_tuple_2::<1, _, _, _, _>(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = tuple_head_3(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_3::<_, _, _, _, V>(
        register_args.p(),
        Ptr::to(&mut MoveArgumentsForBuiltinClosure_3::<BUILTIN, Handle_2<NativeContext>, Args1, i32, Handle_2<U>> {
            masm: masm.p(),
            _of: PhantomData,
        }),
    );
    // Set the context last (to avoid clobbering).
    let context = get_mut_0_tuple_2(args_tuple.p());
    // DCHECK(!ClobberedBy(written_registers, context));
    // DCHECK(!ClobberedBy(written_double_registers, context));
    // DCHECK(MachineTypeMatches(MachineType::any_tagged(), context));
    // Don't allow raw Register here, force materialisation from a constant.
    // This is because setting parameters could have clobbered the register.
    // TODO(leszeks): Include the context register in the parallel moves
    // described above.
    masm.move_register_heap_object(CallInterfaceDescriptor::context_register(), Handle_2::from_handle(*context));
}

pub unsafe fn move_arguments_for_builtin_maglev_assembler_input<
    const BUILTIN: i32,
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    T: Copy,
>(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<Input>,
    args_2: Ptr<Args1>,
    args_3: Ptr<Args2>,
    args_4: Ptr<Args3>,
) where
    Ptr<tuple<Args1, Args2, Args3>>: TupleForEachWithIndexImpl_2<
            MoveArgumentsForBuiltinClosure_3<BUILTIN, Input, Args1, Args2, Args3>,
            Ptr<MoveArgumentsForBuiltinClosure_3<BUILTIN, Input, Args1, Args2, Args3>>,
            T,
        >,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_4::with_4_values_0(args, args_2, args_3, args_4);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_tuple_2::<1, _, _, _, _>(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = tuple_head_3(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_3::<_, _, _, _, T>(
        register_args.p(),
        Ptr::to(&mut MoveArgumentsForBuiltinClosure_3::<BUILTIN, Input, Args1, Args2, Args3> {
            masm: masm.p(),
            _of: PhantomData,
        }),
    );
    // Set the context last (to avoid clobbering).
    // DCHECK(!ClobberedBy(written_registers, context));
    // DCHECK(!ClobberedBy(written_double_registers, context));
    // DCHECK(MachineTypeMatches(MachineType::any_tagged(), context));
    // DCHECK_EQ(Descriptor::context_register(), context.location()->assigned_general_register());
}

pub unsafe fn move_arguments_for_builtin<
    const BUILTIN: i32,
    Args0: Copy,
    Args1: Copy,
    Args2: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    const N: usize,
    const M: usize,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<T>,
    args_2: Ptr<U>,
    args_3: Ptr<V>,
) where
    Ptr<tuple<Ptr<T>, Ptr<U>, Ptr<V>>>: TupleDrop<W, N, ()>,
    Ptr<W>: TupleHead<W, M, X, Y>
        + TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<BUILTIN, Args0, Args1, Args2>, Z>,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple::with_3_values_0(args, args_2, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        <Ptr<tuple<Ptr<T>, Ptr<U>, Ptr<V>>> as TupleDrop<W, N, ()>>::tuple_drop(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = <Ptr<W> as TupleHead<W, M, X, Y>>::tuple_head(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    <Ptr<W> as TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<BUILTIN, Args0, Args1, Args2>, Z>>::tuple_for_each_with_index(register_args.p(), Ptr::to(&mut MoveArgumentsForBuiltinClosure_2::<BUILTIN, Args0, Args1, Args2> { masm: masm.p(), _of: PhantomData }));
    // Set the context last (to avoid clobbering).
    // DCHECK(!ClobberedBy(written_registers, context));
    // DCHECK(!ClobberedBy(written_double_registers, context));
    // DCHECK(MachineTypeMatches(MachineType::any_tagged(), context));
    // DCHECK_EQ(Descriptor::context_register(), context.location()->assigned_general_register());
}

pub unsafe fn move_arguments_for_builtin_i32_iota_view(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<Input>,
    args_2: Ptr<Input>,
    args_3: Ptr<i32>,
    args_4: Ptr<Input>,
    args_5: Ptr<transform_view<CallWithSpreadArgsNoSpreadClosure>>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = TupleInputMoveI32IotaView::with_5_values_0(args, args_2, args_3, args_4, args_5);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_move(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = tuple_head_3(args_tuple_without_context.p());
    let mut stack_args = tuple_drop::<3, _, _, _>(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    let vararg_stack_args = tuple_drop::<0, _, _, _>(stack_args.p());
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if matches!(CallWithSpreadDescriptor::STACK_ARGUMENT_ORDER, StackArgumentOrder::DEFAULT) {
        push_arguments_for_builtin::<
            CallWithSpreadDescriptor,
            _,
            _,
            { CallWithSpreadDescriptor::STACK_ARGUMENT_ORDER as i32 },
        >(masm, vararg_stack_args);
    } else {
        push_arguments_for_builtin::<
            CallWithSpreadDescriptor,
            _,
            _,
            { CallWithSpreadDescriptor::STACK_ARGUMENT_ORDER as i32 },
        >(masm, vararg_stack_args);
    }
    tuple_for_each_with_index_3(
        register_args.p(),
        Ptr::to(&mut MoveArgumentsForBuiltinClosureCallWithSpread { masm: masm.p(), _of: PhantomData }),
    );
    // Set the context last (to avoid clobbering).
    // DCHECK(!ClobberedBy(written_registers, context));
    // DCHECK(!ClobberedBy(written_double_registers, context));
    // DCHECK(MachineTypeMatches(MachineType::any_tagged(), context));
    // DCHECK_EQ(Descriptor::context_register(), context.location()->assigned_general_register());
}

pub unsafe fn move_arguments_for_builtin_move<
    const BUILTIN: i32,
    Args1: Copy,
    T: Copy,
    const N: usize,
    const M: usize,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<Input>,
    args_2: Ptr<Args1>,
) where
    Ptr<tuple_2<Ptr<Input>, Ptr<Args1>>>: TupleDrop<T, N, ()>,
    Ptr<T>: TupleHead<T, M, U, V> + TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_4<BUILTIN, Input, Args1>, W>,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_2::new_0(args, args_2);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        <Ptr<tuple_2<Ptr<Input>, Ptr<Args1>>> as TupleDrop<T, N, ()>>::tuple_drop(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = <Ptr<T> as TupleHead<T, M, U, V>>::tuple_head(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    <Ptr<T> as TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_4<BUILTIN, Input, Args1>, W>>::tuple_for_each_with_index(register_args.p(), Ptr::to(&mut MoveArgumentsForBuiltinClosure_4::<BUILTIN, Input, Args1> { masm: masm.p(), _of: PhantomData }));
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_input_2<
    const BUILTIN: i32,
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    Args4: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
>(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<Input>,
    args_2: Ptr<T>,
    args_3: Ptr<Args2>,
    args_4: Ptr<Args3>,
    args_5: Ptr<U>,
) where
    Ptr<tuple_4<T, Args2, Args3, U>>: TupleForEachWithIndexImpl<
            MoveArgumentsForBuiltinClosure<BUILTIN, Input, Args1, Args2, Args3, Args4>,
            Ptr<MoveArgumentsForBuiltinClosure<BUILTIN, Input, Args1, Args2, Args3, Args4>>,
            V,
        >,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_5::with_5_values_0(args, args_2, args_3, args_4, args_5);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_move(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = tuple_head_4(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_4::<_, _, _, _, _, V>(
        register_args.p(),
        Ptr::to(&mut MoveArgumentsForBuiltinClosure::<BUILTIN, Input, Args1, Args2, Args3, Args4> {
            masm: masm.p(),
            _of: PhantomData,
        }),
    );
    // Set the context last (to avoid clobbering).
    // DCHECK(!ClobberedBy(written_registers, context));
    // DCHECK(!ClobberedBy(written_double_registers, context));
    // DCHECK(MachineTypeMatches(MachineType::any_tagged(), context));
    // DCHECK_EQ(Descriptor::context_register(), context.location()->assigned_general_register());
}

pub unsafe fn move_arguments_for_builtin_input_construct_with_spread_with_feedback(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<Input>,
    args_2: Ptr<Input>,
    args_3: Ptr<Input>,
    args_4: Ptr<i32>,
    args_5: Ptr<Input>,
    args_6: Ptr<TaggedTaggedIndex>,
    args_7: Ptr<Handle_2<FeedbackVector>>,
    args_8: Ptr<transform_view<ConstructWithSpreadArgsNoSpreadClosure>>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = TupleInputMoveInputInput::new(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_input_3(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = tuple_head_5(args_tuple_without_context.p());
    let mut stack_args = tuple_drop_tuple::<5, _, _>(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    let fixed_stack_args =
        tuple_head::<_, TupleHandle<Handle_2<FeedbackVector>>, Handle_2<FeedbackVector>>(stack_args.p());
    let vararg_stack_args = tuple_drop::<
        1,
        _,
        TupleI32IotaView<transform_view<ConstructWithSpreadArgsNoSpreadClosure>>,
        transform_view<ConstructWithSpreadArgsNoSpreadClosure>,
    >(stack_args.p());
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if matches!(ConstructWithSpreadWithFeedbackDescriptor::STACK_ARGUMENT_ORDER, StackArgumentOrder::DEFAULT) {
        push_arguments_for_builtin::<
            ConstructWithSpreadWithFeedbackDescriptor,
            _,
            _,
            { ConstructWithSpreadWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
        >(masm, fixed_stack_args);
        push_arguments_for_builtin::<
            ConstructWithSpreadWithFeedbackDescriptor,
            _,
            _,
            { ConstructWithSpreadWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
        >(masm, vararg_stack_args);
    } else {
        push_arguments_for_builtin::<
            ConstructWithSpreadWithFeedbackDescriptor,
            _,
            _,
            { ConstructWithSpreadWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
        >(masm, vararg_stack_args);
        push_arguments_for_builtin::<
            ConstructWithSpreadWithFeedbackDescriptor,
            _,
            _,
            { ConstructWithSpreadWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
        >(masm, fixed_stack_args);
    }
    tuple_for_each_with_index_5(
        register_args.p(),
        Ptr::to(&mut MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback { masm: masm.p() }),
    );
    // Set the context last (to avoid clobbering).
    // DCHECK(!ClobberedBy(written_registers, context));
    // DCHECK(!ClobberedBy(written_double_registers, context));
    // DCHECK(MachineTypeMatches(MachineType::any_tagged(), context));
    // DCHECK_EQ(Descriptor::context_register(), context.location()->assigned_general_register());
}

pub unsafe fn move_arguments_for_builtin_i32(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<Input>,
    args_2: Ptr<Input>,
    args_3: Ptr<Input>,
    args_4: Ptr<i32>,
    args_5: Ptr<i32>,
    args_6: Ptr<Handle_2<FeedbackVector>>,
    args_7: Ptr<transform_view<ArgsFromToClosure<3, Construct>>>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple =
        TupleInputMoveI32MoveFeedbackVector::new_0(args, args_2, args_3, args_4, args_5, args_6, args_7);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_input(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = tuple_head_4(args_tuple_without_context.p());
    let mut stack_args = tuple_drop_tuple::<4, _, _>(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    let fixed_stack_args =
        tuple_head::<_, TupleHandle<Handle_2<FeedbackVector>>, Handle_2<FeedbackVector>>(stack_args.p());
    let vararg_stack_args = tuple_drop::<
        1,
        _,
        TupleI32IotaView<transform_view<ArgsFromToClosure<3, Construct>>>,
        transform_view<ArgsFromToClosure<3, Construct>>,
    >(stack_args.p());
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if matches!(ConstructWithFeedbackDescriptor::STACK_ARGUMENT_ORDER, StackArgumentOrder::DEFAULT) {
        push_arguments_for_builtin::<
            ConstructWithFeedbackDescriptor,
            _,
            _,
            { ConstructWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
        >(masm, fixed_stack_args);
        push_arguments_for_builtin::<
            ConstructWithFeedbackDescriptor,
            _,
            _,
            { ConstructWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
        >(masm, vararg_stack_args);
    } else {
        push_arguments_for_builtin::<
            ConstructWithFeedbackDescriptor,
            _,
            _,
            { ConstructWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
        >(masm, vararg_stack_args);
        push_arguments_for_builtin::<
            ConstructWithFeedbackDescriptor,
            _,
            _,
            { ConstructWithFeedbackDescriptor::STACK_ARGUMENT_ORDER as i32 },
        >(masm, fixed_stack_args);
    }
    tuple_for_each_with_index_4::<_, _, _, _, _, ()>(
        register_args.p(),
        Ptr::to(&mut MoveArgumentsForBuiltinClosureConstructWithFeedback { masm: masm.p(), _of: PhantomData }),
    );
    // Set the context last (to avoid clobbering).
    // DCHECK(!ClobberedBy(written_registers, context));
    // DCHECK(!ClobberedBy(written_double_registers, context));
    // DCHECK(MachineTypeMatches(MachineType::any_tagged(), context));
    // DCHECK_EQ(Descriptor::context_register(), context.location()->assigned_general_register());
}

pub unsafe fn move_arguments_for_builtin_ref<const BUILTIN: i32, T: Copy, U: Copy>(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<T>,
) where
    U: NewWithValue<T, Ptr<T>>,
    Ptr<U>: TupleSliceImpl<U, 0, ()> + GetRegister<T>,
    MoveArgumentsForBuiltinClosure_5<BUILTIN, Ptr<T>>: CallRegister<T>,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_1::new(args);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop::<0, tuple_1<Ptr<T>>, U, ()>(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = tuple_head::<_, U, ()>(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_2(
        register_args.p(),
        Ptr::to(&mut MoveArgumentsForBuiltinClosure_5::<BUILTIN, Ptr<T>> { masm: masm.p(), _of: PhantomData }),
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_input_3<const BUILTIN: i32, Args1: Copy, Args5: Copy, T: Copy>(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<Input>,
    args_2: Ptr<Args1>,
    args_3: Ptr<Input>,
    args_4: Ptr<Input>,
    args_5: Ptr<Input>,
    args_6: Ptr<Args5>,
    args_7: Ptr<Handle_2<FeedbackVector>>,
) where
    Ptr<tuple_6<Args1, Input, Input, Input, Args5, Handle_2<FeedbackVector>>>:
        TupleSliceImplRegister<Args1, Input, Input, Input, Args5>,
    Ptr<tuple_5<Args1, Input, Input, Input, Args5>>: TupleForEachWithIndexImpl_3<
            MoveArgumentsForBuiltinClosureInput<BUILTIN, Args1, Input, Args5, Handle_2<FeedbackVector>>,
            Ptr<MoveArgumentsForBuiltinClosureInput<BUILTIN, Args1, Input, Args5, Handle_2<FeedbackVector>>>,
        >,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_7::new_0(args, args_2, args_3, args_4, args_5, args_6, args_7);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_input(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = tuple_head_5::<_, Args1, Input, Input, Input, Args5>(args_tuple_without_context.p());
    let mut stack_args = tuple_drop::<5, _, _, _>(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    let fixed_stack_args = tuple_head(stack_args.p());
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    if matches!(STACK_ARGUMENT_ORDER, StackArgumentOrder::DEFAULT) {
        push_arguments_for_builtin::<T, _, _, { STACK_ARGUMENT_ORDER as i32 }>(masm, fixed_stack_args);
    } else {
        push_arguments_for_builtin::<T, _, _, { STACK_ARGUMENT_ORDER as i32 }>(masm, fixed_stack_args);
    }
    tuple_for_each_with_index_5(
        register_args.p(),
        Ptr::to(&mut MoveArgumentsForBuiltinClosureInput::<BUILTIN, Args1, Input, Args5, Handle_2<FeedbackVector>> {
            masm: masm.p(),
            _of: PhantomData,
        }),
    );
    // Set the context last (to avoid clobbering).
    // DCHECK(!ClobberedBy(written_registers, context));
    // DCHECK(!ClobberedBy(written_double_registers, context));
    // DCHECK(MachineTypeMatches(MachineType::any_tagged(), context));
    // DCHECK_EQ(Descriptor::context_register(), context.location()->assigned_general_register());
}

pub unsafe fn move_arguments_for_builtin_tagged_index<
    const BUILTIN: i32,
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    T: Copy,
    U: Copy,
>(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<Input>,
    args_2: Ptr<T>,
    args_3: Ptr<U>,
    args_4: Ptr<Args3>,
    args_5: Ptr<TaggedTaggedIndex>,
    args_6: Ptr<Handle_2<FeedbackVector>>,
) where
    Ptr<tuple_5<T, U, Args3, TaggedTaggedIndex, Handle_2<FeedbackVector>>>: TupleForEachWithIndexImpl_3<
            MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Args1, Args2, Args3>,
            Ptr<MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Args1, Args2, Args3>>,
        >,
{
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_6::new_0(args, args_2, args_3, args_4, args_5, args_6);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_input_2(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = tuple_head_5(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_5(
        register_args.p(),
        Ptr::to(&mut MoveArgumentsForBuiltinClosureTaggedIndex::<BUILTIN, Args1, Args2, Args3> {
            masm: masm.p(),
            _of: PhantomData,
        }),
    );
    // Set the context last (to avoid clobbering).
    // DCHECK(!ClobberedBy(written_registers, context));
    // DCHECK(!ClobberedBy(written_double_registers, context));
    // DCHECK(MachineTypeMatches(MachineType::any_tagged(), context));
    // DCHECK_EQ(Descriptor::context_register(), context.location()->assigned_general_register());
}

pub unsafe fn move_arguments_for_builtin_register<const BUILTIN: i32>(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<Register>,
    args_2: Ptr<Register>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_2::new(args, args_2);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context =
        tuple_drop_tuple::<0, _, crate::src::copies::lib::tuple::TupleRegisterRegister>(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = tuple_head_2(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index(
        register_args.p(),
        Ptr::to(&mut MoveArgumentsForBuiltinClosure_4::<BUILTIN, Ptr<Register>, Ptr<Register>> {
            masm: masm.p(),
            _of: PhantomData,
        }),
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_input<const BUILTIN: i32, T: Copy>(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<Input>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple_1::new_2(args);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop::<0, _, TupleInput, _>(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = tuple_head(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_2::<_, _, T>(
        register_args.p(),
        Ptr::to(&mut MoveArgumentsForBuiltinClosure_5::<BUILTIN, Input> { masm: masm.p(), _of: PhantomData }),
    );
    // Set the context last (to avoid clobbering).
}

pub unsafe fn move_arguments_for_builtin_register_string_substring(
    mut masm: Ptr<MaglevAssembler>,
    args: Ptr<Register>,
    args_2: Ptr<Register>,
    args_3: Ptr<Register>,
) {
    // Put the args into a tuple for easier manipulation.
    let mut args_tuple = tuple::with_3_values(args, args_2, args_3);
    // If there is a context, the first argument is the context parameter. Use
    // the remaining args as the actual arguments. We pass the context first
    // instead of last to avoid ambiguity around dealing with on-stack
    // arguments.
    let mut args_tuple_without_context = tuple_drop_tuple_2::<0, _, _, _, _>(args_tuple.p());
    // Split args into register and stack args.
    let mut register_args = tuple_head_3(args_tuple_without_context.p());
    // Split stack args into fixed and variable.
    // First push stack arguments (if any), since some of these may be in
    // registers and we don't want to clobber them. This supports any thing
    // `masm->Push` supports, including iterator ranges, so the tuple size may be
    // smaller than the number of arguments actually pushed. We push fixed and
    // vararg stack arguments separately, so that there's an appropriate amount
    // of padding between them.
    tuple_for_each_with_index_3::<_, _, _, _, StringSubstringDescriptor>(
        register_args.p(),
        Ptr::to(&mut MoveArgumentsForBuiltinClosure_2::<
            { builtin::StringSubstring },
            Ptr<Register>,
            Ptr<Register>,
            Ptr<Register>,
        > {
            masm: masm.p(),
            _of: PhantomData,
        }),
    );
    // Set the context last (to avoid clobbering).
}

impl<Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy, const BUILTIN: i32, T: Copy>
    MoveArgumentsForBuiltinNativeContextInput<
        Handle_2<NativeContext>,
        Args1,
        Args2,
        Args3,
        Args4,
        BUILTIN,
        Args1,
        Args4,
        T,
    > for Ptr<MaglevAssembler>
where
    Ptr<tuple_4<Args1, Args2, Args3, Args4>>: TupleForEachWithIndexImpl<
            MoveArgumentsForBuiltinClosure<BUILTIN, Handle_2<NativeContext>, Args1, Args2, Args3, Args4>,
            Ptr<MoveArgumentsForBuiltinClosure<BUILTIN, Handle_2<NativeContext>, Args1, Args2, Args3, Args4>>,
            T,
        >,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: Ptr<Handle_2<NativeContext>>,
        args_2: Ptr<Args1>,
        args_3: Ptr<Args2>,
        args_4: Ptr<Args3>,
        args_5: Ptr<Args4>,
    ) {
        move_arguments_for_builtin_native_context::<BUILTIN, Args1, Args2, Args3, Args4, T>(
            masm, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<const BUILTIN: i32, T: Copy>
    MoveArgumentsForBuiltinWith2Args<
        Handle_2<NativeContext>,
        Input,
        Input,
        BUILTIN,
        Handle_2<NativeContext>,
        Input,
        Input,
        T,
        0,
        0,
        (),
        (),
        (),
    > for Ptr<MaglevAssembler>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: Ptr<Handle_2<NativeContext>>,
        args_2: Ptr<Input>,
        args_3: Ptr<Input>,
    ) {
        move_arguments_for_builtin_native_context_2::<BUILTIN, T>(masm, args, args_2, args_3)
    }
}

impl<T: Copy, const BUILTIN: i32, Args1: Copy, U: Copy, V: Copy>
    MoveArgumentsForBuiltinWithArgs<
        Handle_2<NativeContext>,
        T,
        BUILTIN,
        Handle_2<NativeContext>,
        Args1,
        U,
        0,
        0,
        V,
        (),
        (),
    > for Ptr<MaglevAssembler>
where
    U: NewWithValue<T, Ptr<T>>,
    Ptr<U>: TupleSliceImpl<U, 0, ()>
        + TupleForEachWithIndexImpl_4<
            MoveArgumentsForBuiltinClosure_4<BUILTIN, Handle_2<NativeContext>, Args1>,
            Ptr<MoveArgumentsForBuiltinClosure_4<BUILTIN, Handle_2<NativeContext>, Args1>>,
            V,
        >,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: Ptr<Handle_2<NativeContext>>, args_2: Ptr<T>) {
        move_arguments_for_builtin_native_context_3::<BUILTIN, Args1, T, U, V>(masm, args, args_2)
    }
}

impl<T: Copy, U: Copy, const BUILTIN: i32, Args1: Copy, V: Copy>
    MoveArgumentsForBuiltinNativeContext<Handle_2<NativeContext>, T, i32, Handle_2<U>, BUILTIN, Args1, V>
    for Ptr<MaglevAssembler>
where
    Ptr<tuple<T, i32, Handle_2<U>>>: TupleForEachWithIndexImpl_2<
            MoveArgumentsForBuiltinClosure_3<BUILTIN, Handle_2<NativeContext>, Args1, i32, Handle_2<U>>,
            Ptr<MoveArgumentsForBuiltinClosure_3<BUILTIN, Handle_2<NativeContext>, Args1, i32, Handle_2<U>>>,
            V,
        >,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: Ptr<Handle_2<NativeContext>>,
        args_2: Ptr<T>,
        args_3: Ptr<i32>,
        args_4: Ptr<Handle_2<U>>,
    ) {
        move_arguments_for_builtin_maglev_assembler_native_context::<BUILTIN, Args1, T, U, V>(
            masm, args, args_2, args_3, args_4,
        )
    }
}

impl<Args1: Copy, Args2: Copy, Args3: Copy, const BUILTIN: i32, T: Copy>
    MoveArgumentsForBuiltinNativeContext<Input, Args1, Args2, Args3, BUILTIN, Args1, T> for Ptr<MaglevAssembler>
where
    Ptr<tuple<Args1, Args2, Args3>>: TupleForEachWithIndexImpl_2<
            MoveArgumentsForBuiltinClosure_3<BUILTIN, Input, Args1, Args2, Args3>,
            Ptr<MoveArgumentsForBuiltinClosure_3<BUILTIN, Input, Args1, Args2, Args3>>,
            T,
        >,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: Ptr<Input>,
        args_2: Ptr<Args1>,
        args_3: Ptr<Args2>,
        args_4: Ptr<Args3>,
    ) {
        move_arguments_for_builtin_maglev_assembler_input::<BUILTIN, Args1, Args2, Args3, T>(
            masm, args, args_2, args_3, args_4,
        )
    }
}

impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy, const M: usize, const K: usize, X: Copy, Y: Copy, Z: Copy>
    MoveArgumentsForBuiltinWith2Args<Input, T, U, N, Input, T, V, W, M, K, X, Y, Z> for Ptr<MaglevAssembler>
where
    Ptr<tuple<Ptr<Input>, Ptr<T>, Ptr<U>>>: TupleDrop<W, M, ()>,
    Ptr<W>: TupleHead<W, K, X, Y> + TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_2<N, Input, T, V>, Z>,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: Ptr<Input>, args_2: Ptr<T>, args_3: Ptr<U>) {
        move_arguments_for_builtin::<N, Input, T, V, Input, T, U, W, M, K, X, Y, Z>(masm, args, args_2, args_3)
    }
}

rt::forward!(Ptr<MaglevAssembler> as MoveArgumentsForBuiltinWith2Args<Register, Register, i32, { builtin::DetachContextCell }, Ptr<Register>, Ptr<Register>, i32, (), 0, 0, (), (), ()>: move_arguments_for_builtin(masm: Self, args: Ptr<Register>, args_2: Ptr<Register>, args_3: Ptr<i32>) = move_arguments_for_builtin::<{ builtin::DetachContextCell }, Ptr<Register>, Ptr<Register>, i32, Register, Register, i32, tuple<Register, Register, i32>, 0, 3, (), (), DetachContextCellDescriptor>);

impl<const N: i32, T: Copy>
    MoveArgumentsForBuiltinWith2Args<Register, i32, Register, N, Register, i32, Ptr<Register>, T, 0, 0, (), (), ()>
    for Ptr<MaglevAssembler>
where
    StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: Ptr<Register>, args_2: Ptr<i32>, args_3: Ptr<Register>) {
        move_arguments_for_builtin::<
            N,
            Register,
            i32,
            Ptr<Register>,
            Register,
            i32,
            Register,
            tuple<Register, i32, Register>,
            0,
            3,
            (),
            (),
            T,
        >(masm, args, args_2, args_3)
    }
}

rt::forward!(Ptr<MaglevAssembler> as MoveArgumentsForBuiltinNativeContextInput<Input, Input, i32, Input, transform_view<CallWithSpreadArgsNoSpreadClosure>, { builtin::CallWithSpread }, Input, transform_view<CallWithSpreadArgsNoSpreadClosure>, ()>: move_arguments_for_builtin(masm: Self, args: Ptr<Input>, args_2: Ptr<Input>, args_3: Ptr<i32>, args_4: Ptr<Input>, args_5: Ptr<transform_view<CallWithSpreadArgsNoSpreadClosure>>) = move_arguments_for_builtin_i32_iota_view);

impl<Args1: Copy, const BUILTIN: i32, T: Copy, const N: usize, const M: usize, U: Copy, V: Copy, W: Copy>
    MoveArgumentsForBuiltinWithArgs<Input, Args1, BUILTIN, Input, Args1, T, N, M, U, V, W> for Ptr<MaglevAssembler>
where
    Ptr<tuple_2<Ptr<Input>, Ptr<Args1>>>: TupleDrop<T, N, ()>,
    Ptr<T>: TupleHead<T, M, U, V> + TupleForEachWithIndex<MoveArgumentsForBuiltinClosure_4<BUILTIN, Input, Args1>, W>,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: Ptr<Input>, args_2: Ptr<Args1>) {
        move_arguments_for_builtin_move::<BUILTIN, Args1, T, N, M, U, V, W>(masm, args, args_2)
    }
}

impl<T: Copy, const N: i32, U: Copy, V: Copy>
    MoveArgumentsForBuiltinNativeContextInput<Input, Input, Input, i32, T, N, Input, U, V> for Ptr<MaglevAssembler>
where
    Ptr<tuple_4<Input, Input, i32, T>>: TupleForEachWithIndexImpl<
            MoveArgumentsForBuiltinClosure<N, Input, Input, Input, i32, U>,
            Ptr<MoveArgumentsForBuiltinClosure<N, Input, Input, Input, i32, U>>,
            V,
        >,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: Ptr<Input>,
        args_2: Ptr<Input>,
        args_3: Ptr<Input>,
        args_4: Ptr<i32>,
        args_5: Ptr<T>,
    ) {
        move_arguments_for_builtin_input_2::<N, Input, Input, i32, U, Input, T, V>(
            masm, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy>
    MoveArgumentsForBuiltinNativeContextInput<
        Input,
        T,
        U,
        TaggedTaggedIndex,
        Handle_2<FeedbackVector>,
        N,
        V,
        Handle_2<FeedbackVector>,
        W,
    > for Ptr<MaglevAssembler>
where
    Ptr<tuple_4<T, U, TaggedTaggedIndex, Handle_2<FeedbackVector>>>: TupleForEachWithIndexImpl<
            MoveArgumentsForBuiltinClosure<N, Input, V, U, TaggedTaggedIndex, Handle_2<FeedbackVector>>,
            Ptr<MoveArgumentsForBuiltinClosure<N, Input, V, U, TaggedTaggedIndex, Handle_2<FeedbackVector>>>,
            W,
        >,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: Ptr<Input>,
        args_2: Ptr<T>,
        args_3: Ptr<U>,
        args_4: Ptr<TaggedTaggedIndex>,
        args_5: Ptr<Handle_2<FeedbackVector>>,
    ) {
        move_arguments_for_builtin_input_2::<
            N,
            V,
            U,
            TaggedTaggedIndex,
            Handle_2<FeedbackVector>,
            T,
            Handle_2<FeedbackVector>,
            W,
        >(masm, args, args_2, args_3, args_4, args_5)
    }
}

rt::forward!(Ptr<MaglevAssembler> as MoveArgumentsForBuiltinWith6Args<Input, i32, Handle_2<FeedbackVector>, transform_view<ArgsFromToClosure<3, Construct>>, { builtin::Construct_WithFeedback }, ()>: move_arguments_for_builtin(masm: Self, args: Ptr<Input>, args_2: Ptr<Input>, args_3: Ptr<Input>, args_4: Ptr<i32>, args_5: Ptr<i32>, args_6: Ptr<Handle_2<FeedbackVector>>, args_7: Ptr<transform_view<ArgsFromToClosure<3, Construct>>>) = move_arguments_for_builtin_i32);

impl<T: Copy, const BUILTIN: i32, U: Copy> MoveArgumentsForBuiltin<T, BUILTIN, Ptr<T>, U> for Ptr<MaglevAssembler>
where
    U: NewWithValue<T, Ptr<T>>,
    Ptr<U>: TupleSliceImpl<U, 0, ()> + GetRegister<T>,
    MoveArgumentsForBuiltinClosure_5<BUILTIN, Ptr<T>>: CallRegister<T>,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: Ptr<T>) {
        move_arguments_for_builtin_ref::<BUILTIN, T, U>(masm, args)
    }
}

impl<Args1: Copy, Args5: Copy, const BUILTIN: i32, T: Copy>
    MoveArgumentsForBuiltinWith6Args<Args1, Input, Args5, Handle_2<FeedbackVector>, BUILTIN, T> for Ptr<MaglevAssembler>
where
    Ptr<tuple_6<Args1, Input, Input, Input, Args5, Handle_2<FeedbackVector>>>:
        TupleSliceImplRegister<Args1, Input, Input, Input, Args5>,
    Ptr<tuple_5<Args1, Input, Input, Input, Args5>>: TupleForEachWithIndexImpl_3<
            MoveArgumentsForBuiltinClosureInput<BUILTIN, Args1, Input, Args5, Handle_2<FeedbackVector>>,
            Ptr<MoveArgumentsForBuiltinClosureInput<BUILTIN, Args1, Input, Args5, Handle_2<FeedbackVector>>>,
        >,
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(
        masm: Self,
        args: Ptr<Input>,
        args_2: Ptr<Args1>,
        args_3: Ptr<Input>,
        args_4: Ptr<Input>,
        args_5: Ptr<Input>,
        args_6: Ptr<Args5>,
        args_7: Ptr<Handle_2<FeedbackVector>>,
    ) {
        move_arguments_for_builtin_input_3::<BUILTIN, Args1, Args5, T>(
            masm, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl<const BUILTIN: i32>
    MoveArgumentsForBuiltinWithArgs<Register, Register, BUILTIN, Ptr<Register>, Ptr<Register>, (), 0, 0, (), (), ()>
    for Ptr<MaglevAssembler>
{
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: Ptr<Register>, args_2: Ptr<Register>) {
        move_arguments_for_builtin_register::<BUILTIN>(masm, args, args_2)
    }
}

impl<const BUILTIN: i32, T: Copy> MoveArgumentsForBuiltin<Input, BUILTIN, Input, T> for Ptr<MaglevAssembler> {
    #[inline(always)]
    unsafe fn move_arguments_for_builtin(masm: Self, args: Ptr<Input>) {
        move_arguments_for_builtin_input::<BUILTIN, T>(masm, args)
    }
}

rt::forward!(Ptr<MaglevAssembler> as MoveArgumentsForBuiltinWith2Args<Register, Register, Register, { builtin::StringSubstring }, Ptr<Register>, Ptr<Register>, Ptr<Register>, (), 0, 0, (), (), ()>: move_arguments_for_builtin(masm: Self, args: Ptr<Register>, args_2: Ptr<Register>, args_3: Ptr<Register>) = move_arguments_for_builtin_register_string_substring);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltinClosure_5<const BUILTIN: i32, Args0> {
    pub masm: Ptr<Ptr<MaglevAssembler>>,
    pub _of: PhantomData<Args0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltinClosure_3<const BUILTIN: i32, Args0, Args1, Args2, Args3> {
    pub masm: Ptr<Ptr<MaglevAssembler>>,
    pub _of: PhantomData<(Args0, Args1, Args2, Args3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltinClosure<const BUILTIN: i32, Args0, Args1, Args2, Args3, Args4> {
    pub masm: Ptr<Ptr<MaglevAssembler>>,
    pub _of: PhantomData<(Args0, Args1, Args2, Args3, Args4)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltinClosure_2<const BUILTIN: i32, Args0, Args1, Args2> {
    pub masm: Ptr<Ptr<MaglevAssembler>>,
    pub _of: PhantomData<(Args0, Args1, Args2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltinClosureTaggedIndex<const BUILTIN: i32, Args1, Args2, Args3> {
    pub masm: Ptr<Ptr<MaglevAssembler>>,
    pub _of: PhantomData<(Args1, Args2, Args3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltinClosure_4<const BUILTIN: i32, Args0, Args1> {
    pub masm: Ptr<Ptr<MaglevAssembler>>,
    pub _of: PhantomData<(Args0, Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltinClosureInput<const BUILTIN: i32, Args1, Args3, Args5, Args6> {
    pub masm: Ptr<Ptr<MaglevAssembler>>,
    pub _of: PhantomData<(Args1, Args3, Args5, Args6)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback {
    pub masm: Ptr<Ptr<MaglevAssembler>>,
}

impl<const BUILTIN: i32, Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy>
    MoveArgumentsForBuiltinClosure_3<BUILTIN, Args0, Args1, Args2, Args3>
{
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize>(&self, arg: T, index: integral_constant<usize>)
    where
        StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
        MaglevAssembler: Move<Register, T>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        let target = <StaticCallInterfaceDescriptor<U> as GetRegisterParameter>::get_register_parameter(
            index.to_value_type::<N>() as i32,
        );
        <MaglevAssembler as Move<Register, T>>::move_(&(*self.masm), target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args0: Copy, Args1: Copy, Args2: Copy, T: Copy>
    MoveArgumentsForBuiltinClosure_3<BUILTIN, Args0, Args1, Args2, Handle_2<T>>
{
    #[inline]
    pub unsafe fn call_handle<U: Copy, V: Copy, const N: usize>(
        &self,
        arg: Handle_2<U>,
        index: integral_constant<usize>,
    ) where
        StaticCallInterfaceDescriptor<V>: GetRegisterParameter,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        let target = <StaticCallInterfaceDescriptor<V> as GetRegisterParameter>::get_register_parameter(
            index.to_value_type::<N>() as i32,
        );
        (*self.masm).move_register_heap_object(target, Handle_2::from_handle(arg));
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy>
    MoveArgumentsForBuiltinClosure<BUILTIN, Args0, Args1, Args2, Args3, Args4>
{
    #[inline]
    pub unsafe fn call_handle<T: Copy, U: Copy, const N: usize>(
        &self,
        arg: Handle_2<T>,
        index: integral_constant<usize>,
    ) where
        StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        let target = <StaticCallInterfaceDescriptor<U> as GetRegisterParameter>::get_register_parameter(
            index.to_value_type::<N>() as i32,
        );
        (*self.masm).move_register_heap_object(target, Handle_2::from_handle(arg));
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize>(&self, arg: T, index: integral_constant<usize>)
    where
        StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
        MaglevAssembler: Move<Register, T>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        let target = <StaticCallInterfaceDescriptor<U> as GetRegisterParameter>::get_register_parameter(
            index.to_value_type::<N>() as i32,
        );
        <MaglevAssembler as Move<Register, T>>::move_(&(*self.masm), target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_input<T: Copy, const N: usize>(&self, arg: Ptr<Input>, index: integral_constant<usize>)
    where
        StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        <StaticCallInterfaceDescriptor<T> as GetRegisterParameter>::get_register_parameter(
            index.to_value_type::<N>() as i32
        );
        // DCHECK_EQ(target, arg.location()->assigned_general_register());
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args0: Copy, Args1: Copy> MoveArgumentsForBuiltinClosure_4<BUILTIN, Args0, Args1> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize>(&self, arg: T, index: integral_constant<usize>)
    where
        StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
        MaglevAssembler: Move<Register, T>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        let target = <StaticCallInterfaceDescriptor<U> as GetRegisterParameter>::get_register_parameter(
            index.to_value_type::<N>() as i32,
        );
        <MaglevAssembler as Move<Register, T>>::move_(&(*self.masm), target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_input<T: Copy>(&self, arg: Ptr<Input>, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        StaticCallInterfaceDescriptor::<T>::get_register_parameter(index.to_value_type::<0>() as i32);
        // DCHECK_EQ(target, arg.location()->assigned_general_register());
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args0: Copy, Args2: Copy, Args3: Copy>
    MoveArgumentsForBuiltinClosure_3<BUILTIN, Args0, Input, Args2, Args3>
{
    #[inline]
    pub unsafe fn call_input<T: Copy, const N: usize>(&self, arg: Ptr<Input>, index: integral_constant<usize>)
    where
        StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        <StaticCallInterfaceDescriptor<T> as GetRegisterParameter>::get_register_parameter(
            index.to_value_type::<N>() as i32
        );
        // DCHECK_EQ(target, arg.location()->assigned_general_register());
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args0: Copy, Args1: Copy, Args2: Copy>
    MoveArgumentsForBuiltinClosure_2<BUILTIN, Args0, Args1, Args2>
{
    #[inline]
    pub unsafe fn call<T: Copy, const N: usize>(&self, arg: Ptr<Input>, index: integral_constant<usize>)
    where
        StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        <StaticCallInterfaceDescriptor<T> as GetRegisterParameter>::get_register_parameter(
            index.to_value_type::<N>() as i32
        );
        // DCHECK_EQ(target, arg.location()->assigned_general_register());
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, const N: usize>(&self, arg: T, index: integral_constant<usize>)
    where
        StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
        MaglevAssembler: Move<Register, T>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        let target = <StaticCallInterfaceDescriptor<U> as GetRegisterParameter>::get_register_parameter(
            index.to_value_type::<N>() as i32,
        );
        <MaglevAssembler as Move<Register, T>>::move_(&(*self.masm), target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltinClosure_5<{ builtin::CopyFastSmiOrObjectElements }, Ptr<Register>> {
    #[inline]
    pub unsafe fn call(&self, arg: Register, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        let target = StaticCallInterfaceDescriptor::<CopyFastSmiOrObjectElementsDescriptor>::get_register_parameter(
            index.to_value_type::<0>() as i32,
        );
        (*self.masm).move_2_registers(target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltinClosure_5<{ builtin::NewHeapNumber }, Ptr<XMMRegister>> {
    #[inline]
    pub unsafe fn call(&self, arg: XMMRegister, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        let target = StaticCallInterfaceDescriptor::<NewHeapNumberDescriptor>::get_double_register_parameter(
            index.to_value_type::<0>() as i32,
        );
        (*self.masm).move_2_xmm_registers(target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32> MoveArgumentsForBuiltinClosure_5<BUILTIN, Input> {
    #[inline]
    pub unsafe fn call<T: Copy>(&self, arg: Ptr<Input>, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        StaticCallInterfaceDescriptor::<T>::get_register_parameter(index.to_value_type::<0>() as i32);
        // DCHECK_EQ(target, arg.location()->assigned_general_register());
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args1: Copy, Args3: Copy, Args5: Copy, Args6: Copy>
    MoveArgumentsForBuiltinClosureInput<BUILTIN, Args1, Args3, Args5, Args6>
{
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, const N: usize>(&self, arg: T, index: integral_constant<usize>)
    where
        StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
        MaglevAssembler: Move<Register, T>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        let target = <StaticCallInterfaceDescriptor<U> as GetRegisterParameter>::get_register_parameter(
            index.to_value_type::<N>() as i32,
        );
        <MaglevAssembler as Move<Register, T>>::move_(&(*self.masm), target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call<T: Copy, const N: usize>(&self, arg: Ptr<Input>, index: integral_constant<usize>)
    where
        StaticCallInterfaceDescriptor<T>: GetRegisterParameter,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        <StaticCallInterfaceDescriptor<T> as GetRegisterParameter>::get_register_parameter(
            index.to_value_type::<N>() as i32
        );
        // DCHECK_EQ(target, arg.location()->assigned_general_register());
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, T: Copy, Args2: Copy> MoveArgumentsForBuiltinClosure_2<BUILTIN, Input, Handle_2<T>, Args2> {
    #[inline]
    pub unsafe fn call_handle<U: Copy, V: Copy, const N: usize>(
        &self,
        arg: Handle_2<U>,
        index: integral_constant<usize>,
    ) {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        let target = StaticCallInterfaceDescriptor::<V>::get_register_parameter(index.to_value_type::<N>() as i32);
        (*self.masm).move_register_heap_object(target, Handle_2::from_handle(arg));
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args1: Copy, Args2: Copy, Args3: Copy>
    MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Args1, Args2, Args3>
{
    #[inline]
    pub unsafe fn call_handle<T: Copy, U: Copy, const N: usize>(
        &self,
        arg: Handle_2<T>,
        index: integral_constant<usize>,
    ) where
        U: Registers<5>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter_i32(index.to_value_type::<N>() as i32);
        (*self.masm).move_register_heap_object(target, Handle_2::from_handle(arg));
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, const N: usize>(&self, arg: T, index: integral_constant<usize>)
    where
        U: Registers<5>,
        MaglevAssembler: Move<Register, T>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        let target = StaticCallInterfaceDescriptor::<U>::get_register_parameter_i32(index.to_value_type::<N>() as i32);
        <MaglevAssembler as Move<Register, T>>::move_(&(*self.masm), target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl<const BUILTIN: i32, Args2: Copy, Args3: Copy>
    MoveArgumentsForBuiltinClosureTaggedIndex<BUILTIN, Input, Args2, Args3>
{
    #[inline]
    pub unsafe fn call<T: Copy, const N: usize>(&self, arg: Ptr<Input>, index: integral_constant<usize>)
    where
        T: Registers<5>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        StaticCallInterfaceDescriptor::<T>::get_register_parameter_i32(index.to_value_type::<N>() as i32);
        // DCHECK_EQ(target, arg.location()->assigned_general_register());
        // TODO(leszeks): Support iterator range for register args.
    }
}

impl MoveArgumentsForBuiltinClosureConstructWithSpreadWithFeedback {
    #[inline]
    pub unsafe fn call_2<T: Copy, const N: usize>(&self, arg: T, index: integral_constant<usize>)
    where
        MaglevAssembler: Move<Register, T>,
    {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        let target = StaticCallInterfaceDescriptor::<ConstructWithSpreadWithFeedbackDescriptor>::get_register_parameter(
            index.to_value_type::<N>() as i32,
        );
        <MaglevAssembler as Move<Register, T>>::move_(&(*self.masm), target, arg);
        // TODO(leszeks): Support iterator range for register args.
    }

    #[inline]
    pub unsafe fn call<const N: usize>(&self, arg: Ptr<Input>, index: integral_constant<usize>) {
        // Make sure the argument wasn't clobbered by any previous write.
        // DCHECK(!ClobberedBy(written_registers, arg));
        // DCHECK(!ClobberedBy(written_double_registers, arg));
        StaticCallInterfaceDescriptor::<ConstructWithSpreadWithFeedbackDescriptor>::get_register_parameter(
            index.to_value_type::<N>() as i32,
        );
        // DCHECK_EQ(target, arg.location()->assigned_general_register());
        // TODO(leszeks): Support iterator range for register args.
    }
}

pub type MoveArgumentsForBuiltinClosureBitwiseNotWithFeedback = MoveArgumentsForBuiltinClosure_3<
    { builtin::BitwiseNot_WithFeedback },
    Handle_2<NativeContext>,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureGreaterThanOrEqualWithEmbeddedFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::GreaterThanOrEqual_WithEmbeddedFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureStoreGlobalIC = MoveArgumentsForBuiltinClosure<
    { builtin::StoreGlobalIC },
    Input,
    Handle_2<Name>,
    Input,
    TaggedTaggedIndex,
    Handle_2<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureBitwiseAndWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::BitwiseAnd_WithFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureGreaterThanWithEmbeddedFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::GreaterThan_WithEmbeddedFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureBigIntDivideNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntDivideNoThrow }, Handle_2<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureBigIntMultiplyNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntMultiplyNoThrow }, Handle_2<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureFastNewClosure = MoveArgumentsForBuiltinClosure_2<
    { builtin::FastNewClosure },
    Input,
    Handle_2<SharedFunctionInfo>,
    Handle_2<FeedbackCell>,
>;

pub type MoveArgumentsForBuiltinClosureLoadSuperICInput =
    MoveArgumentsForBuiltinClosureTaggedIndex<{ builtin::LoadSuperIC }, Input, Input, Handle_2<Name>>;

pub type MoveArgumentsForBuiltinClosureBigIntBitwiseXorNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntBitwiseXorNoThrow }, Handle_2<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureCreateRegExpLiteral = MoveArgumentsForBuiltinClosure<
    { builtin::CreateRegExpLiteral },
    Handle_2<NativeContext>,
    Handle_2<FeedbackVector>,
    TaggedTaggedIndex,
    Handle_2<String>,
    TaggedSmi,
>;

pub type MoveArgumentsForBuiltinClosureCreateShallowObjectLiteral = MoveArgumentsForBuiltinClosure<
    { builtin::CreateShallowObjectLiteral },
    Handle_2<NativeContext>,
    Handle_2<FeedbackVector>,
    TaggedTaggedIndex,
    Handle_2<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type MoveArgumentsForBuiltinClosureGetTemplateObject = MoveArgumentsForBuiltinClosure<
    { builtin::GetTemplateObject },
    Handle_2<NativeContext>,
    Handle_2<SharedFunctionInfo>,
    Input,
    i32,
    Handle_2<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureBigIntSubtractNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntSubtractNoThrow }, Handle_2<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureDefineNamedOwnIC =
    MoveArgumentsForBuiltinClosureTaggedIndex<{ builtin::DefineNamedOwnIC }, Input, Handle_2<Name>, Input>;

pub type MoveArgumentsForBuiltinClosureShiftRightLogicalWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::ShiftRightLogical_WithFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureLessThanOrEqualWithEmbeddedFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::LessThanOrEqual_WithEmbeddedFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureBigIntShiftRightNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntShiftRightNoThrow }, Handle_2<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureBigIntBitwiseOrNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntBitwiseOrNoThrow }, Handle_2<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureModulusWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::Modulus_WithFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureBigIntLessThan =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntLessThan }, Handle_2<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureLoadGlobalIC = MoveArgumentsForBuiltinClosure_3<
    { builtin::LoadGlobalIC },
    Input,
    Handle_2<Name>,
    TaggedTaggedIndex,
    Handle_2<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureLoadGlobalICInsideTypeof = MoveArgumentsForBuiltinClosure_3<
    { builtin::LoadGlobalICInsideTypeof },
    Input,
    Handle_2<Name>,
    TaggedTaggedIndex,
    Handle_2<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureDecrementWithFeedback = MoveArgumentsForBuiltinClosure_3<
    { builtin::Decrement_WithFeedback },
    Handle_2<NativeContext>,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureStringEqual =
    MoveArgumentsForBuiltinClosure_2<{ builtin::StringEqual }, Input, Handle_2<InternalizedString>, Ptr<Register>>;

pub type MoveArgumentsForBuiltinClosureCallWithSpread = MoveArgumentsForBuiltinClosure<
    { builtin::CallWithSpread },
    Input,
    Input,
    i32,
    Input,
    transform_view<CallWithSpreadArgsNoSpreadClosure>,
>;

pub type MoveArgumentsForBuiltinClosureCallApiCallbackOptimized = MoveArgumentsForBuiltinClosure_3<
    { builtin::CallApiCallbackOptimized },
    Handle_2<NativeContext>,
    Ptr<ExternalReference>,
    i32,
    Handle_2<FunctionTemplateInfo>,
>;

pub type MoveArgumentsForBuiltinClosureLoadICInput = MoveArgumentsForBuiltinClosure<
    { builtin::LoadIC },
    Input,
    Input,
    Handle_2<Name>,
    TaggedTaggedIndex,
    Handle_2<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureLoadICRegister = MoveArgumentsForBuiltinClosure<
    { builtin::LoadIC },
    Input,
    Ptr<Register>,
    Handle_2<Name>,
    TaggedTaggedIndex,
    Handle_2<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureStrictEqualWithEmbeddedFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::StrictEqual_WithEmbeddedFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureBigIntBitwiseAndNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntBitwiseAndNoThrow }, Handle_2<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureIncrementWithFeedback = MoveArgumentsForBuiltinClosure_3<
    { builtin::Increment_WithFeedback },
    Handle_2<NativeContext>,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureForInPrepare = MoveArgumentsForBuiltinClosure_3<
    { builtin::ForInPrepare },
    Input,
    Input,
    TaggedTaggedIndex,
    Handle_2<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureCreateArrayFromSlowBoilerplate = MoveArgumentsForBuiltinClosure<
    { builtin::CreateArrayFromSlowBoilerplate },
    Handle_2<NativeContext>,
    Handle_2<FeedbackVector>,
    TaggedTaggedIndex,
    Handle_2<HeapObject>,
    TaggedSmi,
>;

pub type MoveArgumentsForBuiltinClosureNegateWithFeedback = MoveArgumentsForBuiltinClosure_3<
    { builtin::Negate_WithFeedback },
    Handle_2<NativeContext>,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureConstructForwardVarargs =
    MoveArgumentsForBuiltinClosure<{ builtin::ConstructForwardVarargs }, Input, Input, Input, i32, i32>;

pub type MoveArgumentsForBuiltinClosureBigIntAddNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntAddNoThrow }, Handle_2<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureGetIteratorWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::GetIteratorWithFeedback },
    Input,
    Input,
    TaggedTaggedIndex,
    TaggedTaggedIndex,
    Handle_2<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureCreateObjectFromSlowBoilerplate = MoveArgumentsForBuiltinClosure<
    { builtin::CreateObjectFromSlowBoilerplate },
    Handle_2<NativeContext>,
    Handle_2<FeedbackVector>,
    TaggedTaggedIndex,
    Handle_2<ObjectBoilerplateDescription>,
    TaggedSmi,
>;

pub type MoveArgumentsForBuiltinClosureDeleteProperty =
    MoveArgumentsForBuiltinClosure_3<{ builtin::DeleteProperty }, Input, Input, Input, TaggedSmi>;

pub type MoveArgumentsForBuiltinClosureBitwiseOrWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::BitwiseOr_WithFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureStringAddNoMapCheck =
    MoveArgumentsForBuiltinClosure_2<{ builtin::StringAdd_NoMapCheck }, Handle_2<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureBigIntEqual =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntEqual }, Handle_2<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureCreateShallowArrayLiteral = MoveArgumentsForBuiltinClosure<
    { builtin::CreateShallowArrayLiteral },
    Handle_2<NativeContext>,
    Handle_2<FeedbackVector>,
    TaggedTaggedIndex,
    Handle_2<HeapObject>,
    TaggedSmi,
>;

pub type MoveArgumentsForBuiltinClosureStoreIC =
    MoveArgumentsForBuiltinClosureTaggedIndex<{ builtin::StoreIC }, Input, Handle_2<Name>, Input>;

pub type MoveArgumentsForBuiltinClosureBigIntLessThanOrEqual =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntLessThanOrEqual }, Handle_2<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureForInNext =
    MoveArgumentsForBuiltinClosureInput<{ builtin::ForInNext }, i32, Input, Input, Handle_2<FeedbackVector>>;

pub type MoveArgumentsForBuiltinClosureCallApiCallbackOptimizedNoProfiling = MoveArgumentsForBuiltinClosure_3<
    { builtin::CallApiCallbackOptimizedNoProfiling },
    Handle_2<NativeContext>,
    Ptr<ExternalReference>,
    i32,
    Handle_2<FunctionTemplateInfo>,
>;

pub type MoveArgumentsForBuiltinClosureShiftLeftWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::ShiftLeft_WithFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureLessThanWithEmbeddedFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::LessThan_WithEmbeddedFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureEqualWithEmbeddedFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::Equal_WithEmbeddedFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureConstructWithFeedback = MoveArgumentsForBuiltinClosureInput<
    { builtin::Construct_WithFeedback },
    Input,
    i32,
    Handle_2<FeedbackVector>,
    transform_view<ArgsFromToClosure<3, Construct>>,
>;

pub type MoveArgumentsForBuiltinClosureBigIntModulusNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntModulusNoThrow }, Handle_2<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureStringFastLocaleCompare = MoveArgumentsForBuiltinClosure<
    { builtin::StringFastLocaleCompare },
    Handle_2<NativeContext>,
    Input,
    Input,
    Input,
    Input,
>;

pub type MoveArgumentsForBuiltinClosureConstructFunctionForwardVarargs =
    MoveArgumentsForBuiltinClosure<{ builtin::ConstructFunctionForwardVarargs }, Input, Input, Input, i32, i32>;

pub type MoveArgumentsForBuiltinClosureInstanceOfWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::InstanceOf_WithFeedback },
    Input,
    Input,
    Input,
    i32,
    Ptr<Handle_2<FeedbackVector>>,
>;

pub type MoveArgumentsForBuiltinClosureFastNewFunctionContextEval =
    MoveArgumentsForBuiltinClosure_2<{ builtin::FastNewFunctionContextEval }, Input, Handle_2<ScopeInfo>, u32>;

pub type MoveArgumentsForBuiltinClosureCallForwardVarargs =
    MoveArgumentsForBuiltinClosure_3<{ builtin::CallForwardVarargs }, Input, Input, i32, i32>;

pub type MoveArgumentsForBuiltinClosureMultiplyWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::Multiply_WithFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureExponentiateWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::Exponentiate_WithFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureDivideWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::Divide_WithFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureFastNewFunctionContextFunction =
    MoveArgumentsForBuiltinClosure_2<{ builtin::FastNewFunctionContextFunction }, Input, Handle_2<ScopeInfo>, u32>;

pub type MoveArgumentsForBuiltinClosureKeyedLoadIC = MoveArgumentsForBuiltinClosure<
    { builtin::KeyedLoadIC },
    Input,
    Input,
    Input,
    TaggedTaggedIndex,
    Handle_2<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureBigIntShiftLeftNoThrow =
    MoveArgumentsForBuiltinClosure_2<{ builtin::BigIntShiftLeftNoThrow }, Handle_2<NativeContext>, Input, Input>;

pub type MoveArgumentsForBuiltinClosureLoadSuperICRegister =
    MoveArgumentsForBuiltinClosureTaggedIndex<{ builtin::LoadSuperIC }, Ptr<Register>, Ptr<Register>, Handle_2<Name>>;

pub type MoveArgumentsForBuiltinClosureSubtractWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::Subtract_WithFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureDefineKeyedOwnIC = MoveArgumentsForBuiltinClosureInput<
    { builtin::DefineKeyedOwnIC },
    Input,
    Input,
    TaggedTaggedIndex,
    Handle_2<FeedbackVector>,
>;

pub type MoveArgumentsForBuiltinClosureBitwiseXorWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::BitwiseXor_WithFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureDefineNamedOwnInLiteralIC =
    MoveArgumentsForBuiltinClosureTaggedIndex<{ builtin::DefineNamedOwnInLiteralIC }, Input, Handle_2<Name>, Input>;

pub type MoveArgumentsForBuiltinClosureAddWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::Add_WithFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

pub type MoveArgumentsForBuiltinClosureCallFunctionForwardVarargs =
    MoveArgumentsForBuiltinClosure_3<{ builtin::CallFunctionForwardVarargs }, Input, Input, i32, i32>;

pub type MoveArgumentsForBuiltinClosureShiftRightWithFeedback = MoveArgumentsForBuiltinClosure<
    { builtin::ShiftRight_WithFeedback },
    Handle_2<NativeContext>,
    Input,
    Input,
    i32,
    Handle_2<BytecodeArray>,
>;

impl<const N: i32, T: Copy, U: Copy, V: Copy, W: Copy, const M: usize> Call<i32, Ptr<i32>, W, M>
    for MoveArgumentsForBuiltinClosure_3<N, T, U, i32, V>
where
    StaticCallInterfaceDescriptor<W>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn call(&self, arg: i32, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_3::<N, T, U, i32, V>::call::<i32, W, M>(self, arg, index)
    }
}

impl<const N: i32> Call<ExternalReference, Ptr<ExternalReference>, (), 0>
    for MoveArgumentsForBuiltinClosure_3<
        N,
        Handle_2<NativeContext>,
        Ptr<ExternalReference>,
        i32,
        Handle_2<FunctionTemplateInfo>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, arg: ExternalReference, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_3::<
            N,
            Handle_2<NativeContext>,
            Ptr<ExternalReference>,
            i32,
            Handle_2<FunctionTemplateInfo>,
        >::call::<ExternalReference, CallApiCallbackOptimizedDescriptor, 0>(self, arg, index)
    }
}

impl<const N: i32, T: Copy, U: Copy> Call<TaggedTaggedIndex, Ptr<TaggedTaggedIndex>, U, 0>
    for MoveArgumentsForBuiltinClosure_3<N, Input, T, TaggedTaggedIndex, Handle_2<FeedbackVector>>
where
    StaticCallInterfaceDescriptor<U>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn call(&self, arg: TaggedTaggedIndex, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_3::<N, Input, T, TaggedTaggedIndex, Handle_2<FeedbackVector>>::call::<
            TaggedTaggedIndex,
            U,
            1,
        >(self, arg, index)
    }
}

rt::forward!(MoveArgumentsForBuiltinClosureDeleteProperty as Call<TaggedSmi, Ptr<TaggedSmi>, (), 0>: call(&self, arg: TaggedSmi, index: integral_constant<usize>) = Self::call::<TaggedSmi, DeletePropertyDescriptor, 2>);

impl<U: Copy, const BUILTIN: i32, Args0: Copy, Args1: Copy, Args2: Copy, T: Copy, V: Copy, const N: usize>
    Call<Handle_2<U>, Ptr<Handle_2<U>>, V, N>
    for MoveArgumentsForBuiltinClosure_3<BUILTIN, Args0, Args1, Args2, Handle_2<T>>
where
    StaticCallInterfaceDescriptor<V>: GetRegisterParameter,
{
    #[inline(always)]
    unsafe fn call(&self, arg: Handle_2<U>, index: integral_constant<usize>) {
        MoveArgumentsForBuiltinClosure_3::<BUILTIN, Args0, Args1, Args2, Handle_2<T>>::call_handle::<U, V, N>(
            self, arg, index,
        )
    }
}

rt::forward!(MoveArgumentsForBuiltinClosure_5<{ builtin::CopyFastSmiOrObjectElements }, Ptr<Register>> as CallRegister<Register>: call(&self, arg: Register, index: integral_constant<usize>) = Self::call);
rt::forward!(MoveArgumentsForBuiltinClosure_5<{ builtin::NewHeapNumber }, Ptr<XMMRegister>> as CallRegister<XMMRegister>: call(&self, arg: XMMRegister, index: integral_constant<usize>) = Self::call);

impl MaglevAssembler {
    #[inline]
    pub unsafe fn call_js_builtin(&self, builtin: Builtin, parameter_count: u16) {
        // Non-JS builtins must be called via CallBuiltin().
        rt::dcheck!(Builtins::HasJSLinkage(builtin));
        // This SBXCHECK is a defense-in-depth measure to ensure that we always
        // generate valid calls here (with matching signatures).
        sbxcheck!(
            Builtins::IsCompatibleJSBuiltin(builtin, parameter_count),
            c"Builtins::IsCompatibleJSBuiltin(builtin, parameter_count)"
        );
        self.call_builtin_impl(builtin);
    }

    #[inline]
    pub unsafe fn call_builtin(&self, builtin: Builtin) {
        // JS builtins must be called via call_js_builtin().
        rt::dcheck!(!Builtins::HasJSLinkage(builtin));
        self.call_builtin_impl(builtin);
    }

    #[inline]
    pub unsafe fn call_builtin_impl(&self, builtin: Builtin) {
        // Special case allowing calls to DoubleToI, which takes care to preserve all
        // registers and therefore doesn't require special spill handling.
        // DCHECK(allow_call() || builtin == Builtin::kDoubleToI #ifdef V8_DUMPLING || builtin == Builtin::kDumpFrame
        //     #endif );
        // Checking that the allow_allocate effect is correct.
        // TODO(dmercadier): also check this on Bazel (currently disabled by the
        // "ifndef GOOGLE3" check), which requires linking the dynamically generated
        // builtins-effects.cc in the final v8 binary.

        // DCHECK_IMPLIES(!allow_allocate(), builtin == Builtin::kDoubleToI || #ifdef V8_DUMPLING builtin ==
        //     Builtin::kDumpFrame || #endif !builtin_can_allocate(builtin));
        // Temporaries have to be reset before calling CallBuiltin, in case it uses
        // temporaries that alias register parameters.
        rt::object!(reset_temps = TemporaryRegisterScope::construct(self.p()));
        reset_temps.reset_to_default();
        MacroAssembler::call_builtin(self, builtin);
    }
}

pub trait MoveArgumentsForBuiltinNativeContextInput<Args0, T, Args2, Args3, U, const BUILTIN: i32, Args1, Args4, V>:
    Sized
{
    unsafe fn move_arguments_for_builtin(
        masm: Ptr<MaglevAssembler>,
        args: Ptr<Args0>,
        args_2: Ptr<T>,
        args_3: Ptr<Args2>,
        args_4: Ptr<Args3>,
        args_5: Ptr<U>,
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
    unsafe fn move_arguments_for_builtin(masm: Ptr<MaglevAssembler>, args: Ptr<T>, args_2: Ptr<U>, args_3: Ptr<V>);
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
    Y,
>: Sized
{
    unsafe fn move_arguments_for_builtin(masm: Ptr<MaglevAssembler>, args: Ptr<T>, args_2: Ptr<U>);
}

pub trait MoveArgumentsForBuiltinNativeContext<Args0, T, Args2, Args3, const BUILTIN: i32, Args1, U>: Sized {
    unsafe fn move_arguments_for_builtin(
        masm: Ptr<MaglevAssembler>,
        args: Ptr<Args0>,
        args_2: Ptr<T>,
        args_3: Ptr<Args2>,
        args_4: Ptr<Args3>,
    );
}

pub trait MoveArgumentsForBuiltinWith6Args<Args1, Args3, Args5, Args6, const BUILTIN: i32, T>: Sized {
    unsafe fn move_arguments_for_builtin(
        masm: Ptr<MaglevAssembler>,
        args: Ptr<Input>,
        args_2: Ptr<Args1>,
        args_3: Ptr<Input>,
        args_4: Ptr<Args3>,
        args_5: Ptr<Args3>,
        args_6: Ptr<Args5>,
        args_7: Ptr<Args6>,
    );
}

pub trait MoveArgumentsForBuiltin<T, const BUILTIN: i32, Args0, U>: Sized {
    unsafe fn move_arguments_for_builtin(masm: Ptr<MaglevAssembler>, args: Ptr<T>);
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn call_builtin_args_tagged_index(
        &self,
        args: Ptr<Input>,
        args_2: Ptr<Input>,
        args_3: Ptr<Input>,
        args_4: Ptr<i32>,
        args_5: Ptr<Input>,
        args_6: Ptr<TaggedTaggedIndex>,
        args_7: Ptr<Handle_2<FeedbackVector>>,
        args_8: Ptr<transform_view<ConstructWithSpreadArgsNoSpreadClosure>>,
    ) {
        move_arguments_for_builtin_input_construct_with_spread_with_feedback(
            self.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        self.call_builtin(builtin::ConstructWithSpread_WithFeedback);
    }

    #[inline]
    pub unsafe fn call_runtime(&self, fid: FunctionId) {
        // DCHECK(allow_call());
        // Temporaries have to be reset before calling CallRuntime, in case it uses
        // temporaries that alias register parameters.
        rt::object!(reset_temps = TemporaryRegisterScope::construct(self.p()));
        reset_temps.reset_to_default();
        MacroAssembler::call_runtime(self, fid);
    }

    #[inline]
    pub unsafe fn call_runtime_with_num_args(&self, fid: FunctionId, num_args: i32) {
        // DCHECK(allow_call());
        // Temporaries have to be reset before calling CallRuntime, in case it uses
        // temporaries that alias register parameters.
        rt::object!(reset_temps = TemporaryRegisterScope::construct(self.p()));
        reset_temps.reset_to_default();
        MacroAssembler::call_runtime_with_num_arguments(self, fid, num_args);
    }

    #[inline]
    pub unsafe fn set_map_as_root(&self, object: Register, map: RootIndex) {
        self.store_tagged_root(field_mem_operand(object, offset_of!(HeapObject, map) as i32), map);
    }

    #[inline]
    pub unsafe fn smi_tag_int32_and_jump_if_fail_register(
        &self,
        dst: Register,
        src: Register,
        fail: Ptr<Label>,
        distance: LabelDistance,
    ) {
        let cond = self.try_smi_tag_int32(dst, src);
        self.jump_if(negate_condition(cond), fail, distance);
    }

    #[inline]
    pub unsafe fn smi_tag_int32_and_jump_if_fail(&self, reg: Register, fail: Ptr<Label>, distance: LabelDistance) {
        self.smi_tag_int32_and_jump_if_fail_register(reg, reg, fail, distance);
    }

    #[inline]
    pub unsafe fn smi_tag_int32_and_jump_if_success(
        &self,
        dst: Register,
        src: Register,
        success: Ptr<Label>,
        distance: LabelDistance,
    ) {
        let cond = self.try_smi_tag_int32(dst, src);
        self.jump_if(cond, success, distance);
    }

    #[inline]
    pub unsafe fn unchecked_smi_tag_int32_with_src(&self, dst: Register, src: Register) {
        self.try_smi_tag_int32(dst, src);
    }

    #[inline]
    pub unsafe fn unchecked_smi_tag_int32(&self, reg: Register) { self.unchecked_smi_tag_int32_with_src(reg, reg); }

    #[inline]
    pub unsafe fn smi_tag_uint32_and_jump_if_fail_register(
        &self,
        dst: Register,
        src: Register,
        fail: Ptr<Label>,
        distance: LabelDistance,
    ) {
        // Perform an unsigned comparison against Smi::MAX_VALUE.
        self.compare_int32_and_jump_if_i32(src, Smi::MAX_VALUE, Condition::UNSIGNED_GREATER_THAN, fail, distance);
        self.try_smi_tag_int32(dst, src);
    }

    #[inline]
    pub unsafe fn smi_tag_uint32_and_jump_if_fail(&self, reg: Register, fail: Ptr<Label>, distance: LabelDistance) {
        self.smi_tag_uint32_and_jump_if_fail_register(reg, reg, fail, distance);
    }

    #[inline]
    pub unsafe fn smi_tag_int_ptr_and_jump_if_fail(
        &self,
        dst: Register,
        src: Register,
        fail: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.check_int_ptr_is_smi(src, fail, distance);
        // If the int_ptr is in the Smi range, we can treat it as Int32.
        self.try_smi_tag_int32(dst, src);
    }

    #[inline]
    pub unsafe fn smi_tag_int_ptr_and_jump_if_success(
        &self,
        dst: Register,
        src: Register,
        success: Ptr<Label>,
        distance: LabelDistance,
    ) {
        let mut done = Label::new();
        self.smi_tag_int_ptr_and_jump_if_fail(dst, src, done.p(), LabelDistance::Far);
        self.jump(success, distance);
        self.bind(done.p());
    }

    #[inline]
    pub unsafe fn smi_tag_uint32_and_jump_if_success(
        &self,
        dst: Register,
        src: Register,
        success: Ptr<Label>,
        distance: LabelDistance,
    ) {
        let mut fail = Label::new();
        self.smi_tag_uint32_and_jump_if_fail_register(dst, src, fail.p(), LabelDistance::Near);
        self.jump(success, distance);
        self.bind(fail.p());
    }

    #[inline]
    pub unsafe fn unchecked_smi_tag_uint32_with_src(&self, dst: Register, src: Register) {
        if FlagValues::DEBUG_CODE.to_value() {
            // Perform an unsigned comparison against Smi::MAX_VALUE.
            self.compare_int32_and_assert_i32(
                src,
                Smi::MAX_VALUE,
                Condition::UNSIGNED_LESS_THAN_EQUAL,
                AbortReason::InputDoesNotFitSmi,
            );
        }
        self.try_smi_tag_int32(dst, src);
    }

    #[inline]
    pub unsafe fn unchecked_smi_tag_uint32(&self, reg: Register) { self.unchecked_smi_tag_uint32_with_src(reg, reg); }

    #[inline]
    pub unsafe fn check_int_ptr_is_smi(&self, obj: Register, fail: Ptr<Label>, distance: LabelDistance) {
        // TODO(388844115): Optimize this per platform.
        let smi_max_value_int32 = Smi::MAX_VALUE;
        let smi_min_value_int32 = Smi::MIN_VALUE;
        self.compare_int_ptr_and_jump_if_i32(obj, smi_max_value_int32, Condition::GREATER_THAN, fail, distance);
        self.compare_int_ptr_and_jump_if_i32(obj, smi_min_value_int32, Condition::LESS_THAN, fail, distance);
    }

    #[inline]
    pub unsafe fn smi_add_constant(&self, reg: Register, value: i32, fail: Ptr<Label>, distance: LabelDistance) {
        self.smi_add_constant_register(reg, reg, value, fail, distance);
    }

    #[inline]
    pub unsafe fn smi_sub_constant(&self, reg: Register, value: i32, fail: Ptr<Label>, distance: LabelDistance) {
        self.smi_sub_constant_register(reg, reg, value, fail, distance);
    }

    #[inline]
    pub unsafe fn jump_if_string_map(
        &self,
        map: Register,
        target: Ptr<Label>,
        distance: LabelDistance,
        jump_if_true: bool,
    ) {
        // All string maps are allocated at the start of the read only heap. Thus,
        // non-strings must have maps with larger (compressed) addresses.
        self.compare_int32_and_jump_if_i32(
            map,
            STRING_MAP_UPPER_BOUND as i32,
            if jump_if_true { Condition::UNSIGNED_LESS_THAN_EQUAL } else { Condition::UNSIGNED_GREATER_THAN },
            target,
            distance,
        );
    }

    #[inline]
    pub unsafe fn jump_if_string(&self, heap_object: Register, target: Ptr<Label>, distance: LabelDistance) {
        rt::object!(temps = TemporaryRegisterScope::construct(self.p()));
        let scratch = temps.acquire_scratch();
        self.load_compressed_map(scratch, heap_object);
        self.jump_if_string_map(scratch, target, distance, true);
    }

    #[inline]
    pub unsafe fn jump_if_not_string(&self, heap_object: Register, target: Ptr<Label>, distance: LabelDistance) {
        rt::object!(temps = TemporaryRegisterScope::construct(self.p()));
        let scratch = temps.acquire_scratch();
        self.load_compressed_map(scratch, heap_object);
        self.jump_if_string_map(scratch, target, distance, false);
    }

    #[inline]
    pub unsafe fn check_js_any_is_string_and_branch(
        &self,
        heap_object: Register,
        if_true: Ptr<Label>,
        true_distance: LabelDistance,
        fallthrough_when_true: bool,
        if_false: Ptr<Label>,
        false_distance: LabelDistance,
        fallthrough_when_false: bool,
    ) {
        self.branch_on_object_type_in_range(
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
    pub unsafe fn string_length(&self, result: Register, string: Register) {
        if FlagValues::DEBUG_CODE.to_value() {
            // Check if {string} is a string.
            self.assert_object_type_in_range(
                string,
                instance_types::FIRST_STRING_TYPE,
                LAST_STRING_TYPE,
                AbortReason::UnexpectedValue,
            );
        }
        self.load_signed_field(
            result,
            field_mem_operand(string, offset_of!(String, length) as i32),
            size_of::<i32>() as i32,
        );
    }

    #[inline]
    pub unsafe fn load_map_for_compare(&self, dst: Register, obj: Register) { self.load_compressed_map(dst, obj); }

    #[inline]
    pub unsafe fn define_lazy_deopt_point(&self, info: Ptr<LazyDeoptInfo>) {
        info.set_deopting_call_return_pc(self.pc_offset_for_safepoint());
        self.code_gen_state().push_lazy_deopt(info);
        {
            rt::object!(
                MaglevSafepointTableBuilderSafepoint,
                t = self.safepoint_table_builder().define_safepoint(self.p().cast())
            );
        }
        self.maybe_emit_place_holder_for_deopt();
    }

    #[inline]
    pub unsafe fn define_exception_handler_point(&self, node: Ptr<NodeBase>) {
        let info = node.exception_handler_info_mut();
        if !info.has_exception_handler() {
            return;
        }
        info.set_pc_offset(self.pc_offset_for_safepoint());
        self.code_gen_state().push_handler_info(node);
    }

    #[inline]
    pub unsafe fn define_exception_handler_and_lazy_deopt_point(&self, node: Ptr<NodeBase>) {
        self.define_exception_handler_point(node);
        self.define_lazy_deopt_point(node.lazy_deopt_info_mut());
    }
}

impl SaveRegisterStateForCall {
    #[inline]
    pub unsafe fn define_safepoint_with_lazy_deopt(&self, lazy_deopt_info: Ptr<LazyDeoptInfo>) {
        lazy_deopt_info.set_deopting_call_return_pc(self.masm.pc_offset_for_safepoint());
        self.masm.code_gen_state().push_lazy_deopt(lazy_deopt_info);
        self.define_safepoint();
        self.masm.maybe_emit_place_holder_for_deopt();
    }
}

impl MaglevAssembler {
    pub unsafe fn allocate_heap_number(
        &self,
        register_snapshot: RegisterSnapshot,
        result: Register,
        value: XMMRegister,
    ) {
        // In the case we need to call the runtime, we should spill the value
        // register. Even if it is not live in the next node, otherwise the
        // allocation call might trash it.
        register_snapshot.live_double_registers.set(value);
        self.allocate(
            register_snapshot,
            result,
            size_of::<HeapNumber>() as i32,
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        self.set_map_as_root(result, RootIndex::HeapNumberMap);
        self.store_float64(field_mem_operand(result, offset_of!(HeapNumber, value) as i32), value);
    }

    pub unsafe fn allocate_two_byte_string(&self, register_snapshot: RegisterSnapshot, result: Register, length: i32) {
        let size = SeqTwoByteString::size_for(length);
        self.allocate(register_snapshot, result, size, AllocationType::Young, AllocationAlignment::TaggedAligned);
        self.store_tagged_signed_field_smi(result, size.wrapping_sub(OBJECT_ALIGNMENT as i32), Smi::zero());
        self.set_map_as_root(result, RootIndex::SeqTwoByteStringMap);
        self.store_int32_field(result, offset_of!(Name, raw_hash_field) as i32, Name::EMPTY_HASH_FIELD);
        self.store_int32_field(result, offset_of!(String, length) as i32, length);
    }

    pub unsafe fn from_any_to_register(&self, input: ConstInput, scratch: Register) -> Register {
        if input.operand().is_constant() {
            input.node().load_to_register(self.p(), scratch);
            return scratch;
        }
        let operand = AllocatedOperand::cast_instruction_operand(input.operand());
        if operand.is_register() {
            to_register(input.operand())
        } else {
            rt::dcheck!(InstructionOperand::is_stack_slot(&operand));
            self.move_register_operand(scratch, self.to_mem_operand(input.operand()));
            scratch
        }
    }

    pub unsafe fn load_single_character_string(&self, result: Register, char_code: i32) {
        rt::dcheck!(char_code >= 0);
        rt::dcheck!(char_code <= String::MAX_ONE_BYTE_CHAR_CODE);
        self.load_root(result, RootsTable::single_character_string_index(char_code));
    }

    pub unsafe fn load_data_field(
        &self,
        access_info: Ptr<PolymorphicAccessInfo>,
        result: Register,
        object: Register,
        scratch: Register,
    ) {
        let mut load_source = object;
        // Resolve property holder.
        if access_info.holder().has_value() {
            load_source = scratch;
            self.move_register_heap_object(load_source, Handle_2::from_handle(access_info.holder().value().object()));
        }
        let field_index = access_info.field_index();
        if !field_index.is_inobject() {
            let load_source_object = load_source;
            if load_source.eq(object.base) {
                load_source = scratch;
            }
            // The field is in the property array, first load it from there.
            self.load_tagged_field_register(
                load_source,
                load_source_object,
                offset_of!(JSReceiver, properties_or_hash) as i32,
            );
        }
        self.load_tagged_field_register(result, load_source, field_index.offset());
    }

    pub unsafe fn jump_if_not_undetectable(
        &self,
        object: Register,
        scratch: Register,
        check_type: CheckType,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        if matches!(check_type, CheckType::CheckHeapObject) {
            self.jump_if_smi(object, target, distance);
        } else {
            FlagValues::DEBUG_CODE.to_value();
        }
        // For heap objects, check the map's undetectable bit.
        self.load_map(scratch, object);
        self.test_uint8_and_jump_if_all_clear(
            field_mem_operand(scratch, offset_of!(Map, bit_field) as i32),
            BitField::<bool, 1, 1, u8>::MASK_BOOL,
            target,
            distance,
        );
    }

    pub unsafe fn jump_if_undetectable(
        &self,
        object: Register,
        scratch: Register,
        check_type: CheckType,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        let mut detectable = Label::new();
        if matches!(check_type, CheckType::CheckHeapObject) {
            self.jump_if_smi(object, detectable.p(), LabelDistance::Near);
        } else {
            FlagValues::DEBUG_CODE.to_value();
        }
        // For heap objects, check the map's undetectable bit.
        self.load_map(scratch, object);
        self.test_uint8_and_jump_if_any_set(
            field_mem_operand(scratch, offset_of!(Map, bit_field) as i32),
            BitField::<bool, 1, 1, u8>::MASK_BOOL,
            target,
            distance,
        );
        self.bind(detectable.p());
    }

    pub unsafe fn jump_if_not_callable(
        &self,
        object: Register,
        scratch: Register,
        check_type: CheckType,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        if matches!(check_type, CheckType::CheckHeapObject) {
            self.jump_if_smi(object, target, distance);
        } else {
            FlagValues::DEBUG_CODE.to_value();
        }
        self.load_map(scratch, object);
        self.test_uint8_and_jump_if_all_clear(
            field_mem_operand(scratch, offset_of!(Map, bit_field) as i32),
            BitField::<bool, 0, 1, u8>::MASK_BOOL,
            target,
            distance,
        );
    }

    pub unsafe fn ensure_writable_fast_elements(
        &self,
        mut register_snapshot: RegisterSnapshot,
        mut elements: Register,
        mut object: Register,
        scratch: Register,
    ) {
        let mut done = ZoneLabelRef::from_maglev_assembler(self.p());
        self.compare_map_with_root(elements, RootIndex::FixedArrayMap, scratch);
        self.jump_to_deferred_if_condition::<usize, u8, u8, RegisterSnapshot, _, _, _, _, Register, Register, RegisterSnapshot>(Condition::NOT_EQUAL, Some(|masm: *mut Self, done: usize, object: u8, result_reg: u8, snapshot: RegisterSnapshot| {
            let masm = Ptr::new(masm);
            let mut done: ZoneLabelRef = rt::same_bytes(done);
            let mut object: Register = rt::same_bytes(object);
            let result_reg: Register = rt::same_bytes(result_reg);
            {
                snapshot.live_registers.clear(result_reg);
                snapshot.live_tagged_registers.clear(result_reg);
                rt::scoped!(SaveRegisterStateForCall, save_register_state = SaveRegisterStateForCall::new(masm, snapshot));
                masm.call_builtin_args_with_arg::<{ builtin::CopyFastSmiOrObjectElements }, Ptr<Register>, _, TupleRegister>(object.p());
                save_register_state.define_safepoint();
                masm.move_2_registers(result_reg, RETURN_REGISTER0);
            }
            masm.jump(done.deref(), LabelDistance::Far);
        }), done.p(), object.p(), elements.p(), register_snapshot.p());
        self.bind(done.deref());
    }

    pub unsafe fn to_boolean(
        &self,
        mut value: Register,
        check_type: CheckType,
        mut is_true: ZoneLabelRef,
        mut is_false: ZoneLabelRef,
        fallthrough_when_true: bool,
    ) {
        rt::object!(temps = TemporaryRegisterScope::construct(self.p()));
        if matches!(check_type, CheckType::CheckHeapObject) {
            // Check if {{value}} is Smi. Going through jump_if_smi rather than a
            // CheckSmi condition lets arm64 use tbz instead of tst+b.eq.
            if FlagValues::CODE_COMMENTS.to_value() {
                self.record_comment(
                    string_view::of(c"-- Jump to deferred code"),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_416_VALUE.p() }),
                );
            }
            self.jump_if_smi(
                value,
                self.make_deferred_code_ref::<Ptr<ZoneLabelRef>, u8, usize, usize, _, _, _, Register>(
                    Some(|masm: *mut Self, value: u8, is_true: usize, is_false: usize| {
                        let masm = Ptr::new(masm);
                        let mut value: Register = rt::same_bytes(value);
                        let mut is_true: ZoneLabelRef = rt::same_bytes(is_true);
                        let mut is_false: ZoneLabelRef = rt::same_bytes(is_false);
                        // Check if {value} is not zero.
                        masm.compare_smi_and_jump_if(
                            value,
                            Smi::from_int(0),
                            Condition::EQUAL,
                            is_false.deref(),
                            LabelDistance::Far,
                        );
                        masm.jump(is_true.deref(), LabelDistance::Far);
                    }),
                    value.p(),
                    is_true.p(),
                    is_false.p(),
                ),
                LabelDistance::Far,
            );
        } else {
            FlagValues::DEBUG_CODE.to_value();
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
        self.compare_int32_and_jump_if_i32(
            value,
            crate::static_roots::TrueValue as i32,
            Condition::UNSIGNED_LESS_THAN,
            is_false.deref(),
            LabelDistance::Far,
        );
        // Reuse the condition flags from the above int32 compare to also check for
        // the true value itself.
        self.jump_if(Condition::EQUAL, is_true.deref(), LabelDistance::Far);
        let mut map = temps.acquire_scratch();
        self.load_map(map, value);
        if !self.compilation_info().broker().dependencies().depend_on_no_undetectable_objects_protector() {
            // Check if {{value}} is undetectable.
            self.test_uint8_and_jump_if_any_set(
                field_mem_operand(map, offset_of!(Map, bit_field) as i32),
                BitField::<bool, 1, 1, u8>::MASK_BOOL,
                is_false.deref(),
                LabelDistance::Far,
            );
        }
        // Check if {{value}} is a HeapNumber.
        self.jump_if_root(
            map,
            RootIndex::HeapNumberMap,
            self.make_deferred_code_ref::<Ptr<ZoneLabelRef>, u8, usize, usize, _, _, _, Register>(
                Some(|masm: *mut Self, value: u8, is_true: usize, is_false: usize| {
                    let masm = Ptr::new(masm);
                    let mut value: Register = rt::same_bytes(value);
                    let mut is_true: ZoneLabelRef = rt::same_bytes(is_true);
                    let mut is_false: ZoneLabelRef = rt::same_bytes(is_false);
                    masm.compare_double_and_jump_if_zero_or_nan(
                        field_mem_operand(value, offset_of!(HeapNumber, value) as i32),
                        is_false.deref(),
                        LabelDistance::Far,
                    );
                    masm.jump(is_true.deref(), LabelDistance::Far);
                }),
                value.p(),
                is_true.p(),
                is_false.p(),
            ),
            LabelDistance::Far,
        );
        // Check if {{value}} is a BigInt.
        // {{map}} is not needed after this check, we pass to the deferred code, so it
        // can be added to the temporary registers.
        self.jump_if_root(
            map,
            RootIndex::BigIntMap,
            self.make_deferred_code::<u8, u8, usize, usize, _, _, _, _, Register, ZoneLabelRef, ZoneLabelRef>(
                Some(|masm: *mut Self, value: u8, map: u8, is_true: usize, is_false: usize| {
                    let masm = Ptr::new(masm);
                    let mut value: Register = rt::same_bytes(value);
                    let mut map: Register = rt::same_bytes(map);
                    let mut is_true: ZoneLabelRef = rt::same_bytes(is_true);
                    let mut is_false: ZoneLabelRef = rt::same_bytes(is_false);
                    rt::object!(temps = TemporaryRegisterScope::construct(masm));
                    temps.include_scratch(map);
                    masm.test_int32_and_jump_if_all_clear_operand(
                        field_mem_operand(value, offset_of!(BigInt, base.bitfield) as i32),
                        BIT_FIELD_MASK_8 as i32,
                        is_false.deref(),
                        LabelDistance::Far,
                    );
                    masm.jump(is_true.deref(), LabelDistance::Far);
                }),
                value.p(),
                map.p(),
                is_true.p(),
                is_false.p(),
            ),
            LabelDistance::Far,
        );
        // Otherwise true.
        if !fallthrough_when_true {
            self.jump(is_true.deref(), LabelDistance::Far);
        }
    }

    /// Loads {obj} with LoadRoot if it is an immortal immovable root, and returns
    /// whether it did.
    pub unsafe fn try_load_root(&self, dst: Register, obj: Handle_2<HeapObject>) -> bool {
        let mut root_index = RootIndex::UndefinedValue;
        if !self.isolate().roots_table().is_root_handle(obj, root_index.p())
            || !RootsTable::is_immortal_immovable(root_index)
        {
            return false;
        }
        self.load_root(dst, root_index);
        true
    }

    pub unsafe fn materialise_value_node(&self, dst: Register, value: Ptr<ValueNode>) {
        match value.opcode() {
            Opcode::Int32Constant => {
                let int_value = (*value).cast_mut::<Int32Constant>().value();
                if Smi::is_valid(int_value) {
                    self.move_register_smi(dst, Smi::from_int(int_value));
                } else {
                    self.move_heap_number(dst, int_value as f64);
                }
                return;
            }
            Opcode::IntPtrConstant => {
                let intptr_value = (*value).cast_mut::<IntPtrConstant>().value();
                if intptr_value <= i32::MAX as isize && Smi::is_valid(intptr_value as i32) {
                    self.move_register_smi(dst, Smi::from_int(intptr_value as i32));
                } else {
                    self.move_heap_number(dst, intptr_value as f64);
                }
                return;
            }
            Opcode::Uint32Constant => {
                let uint_value = (*value).cast_mut::<Uint32Constant>().value();
                if Smi::is_valid_u32(uint_value) {
                    self.move_register_smi(dst, Smi::from_int(uint_value as i32));
                } else {
                    self.move_heap_number(dst, uint_value as f64);
                }
                return;
            }
            Opcode::Float64Constant => {
                let double_value = (*value).cast_mut::<Float64Constant>().value().get_scalar();
                let mut smi_value: i32 = 0;
                if double_to_smi_integer(double_value, smi_value.p()) {
                    self.move_register_smi(dst, Smi::from_int(smi_value));
                } else {
                    self.move_heap_number(dst, double_value);
                }
                return;
            }
            Opcode::HoleyFloat64Constant => {
                let float64_value = (*value).cast_mut::<HoleyFloat64Constant>().value();
                if float64_value.is_undefined_or_hole_nan() {
                    self.load_root(dst, RootIndex::UndefinedValue);
                    return;
                }
                let double_value = float64_value.get_scalar();
                let mut smi_value: i32 = 0;
                if double_to_smi_integer(double_value, smi_value.p()) {
                    self.move_register_smi(dst, Smi::from_int(smi_value));
                } else {
                    self.move_heap_number(dst, double_value);
                }
                return;
            }
            _ => {}
        }
        rt::dcheck!(!value.regalloc_info().allocation().is_constant());
        rt::dcheck!(value.regalloc_info().allocation().is_any_stack_slot());
        let mut builtin_input_value =
            StaticCallInterfaceDescriptor::<NewHeapNumberDescriptor>::get_double_register_parameter(
                NewHeapNumberDescriptorParameterIndices::Value as i32,
            );
        let src = self.to_mem_operand(Ptr::to(&mut value.regalloc_info().allocation()));
        match value.properties().value_representation() {
            ValueRepresentation::Int32 => {
                let mut done = Label::new();
                rt::object!(temps = TemporaryRegisterScope::construct(self.p()));
                let scratch = temps.acquire_scratch();
                self.move_register_operand(scratch, src);
                self.smi_tag_int32_and_jump_if_success(dst, scratch, done.p(), LabelDistance::Near);
                // If smi tagging fails, instead of bailing out (deopting), we change
                // representation to a HeapNumber.
                self.int32_to_double(builtin_input_value, scratch);
                self.call_builtin_args_with_arg::<{ builtin::NewHeapNumber }, Ptr<XMMRegister>, _, TupleXMMRegister>(
                    builtin_input_value.p(),
                );
                self.move_2_registers(dst, RETURN_REGISTER0);
                self.bind(done.p());
            }
            ValueRepresentation::Uint32 => {
                let mut done = Label::new();
                rt::object!(temps = TemporaryRegisterScope::construct(self.p()));
                let scratch = temps.acquire_scratch();
                self.move_register_operand(scratch, src);
                self.smi_tag_uint32_and_jump_if_success(dst, scratch, done.p(), LabelDistance::Near);
                // If smi tagging fails, instead of bailing out (deopting), we change
                // representation to a HeapNumber.
                self.uint32_to_double(builtin_input_value, scratch);
                self.call_builtin_args_with_arg::<{ builtin::NewHeapNumber }, Ptr<XMMRegister>, _, TupleXMMRegister>(
                    builtin_input_value.p(),
                );
                self.move_2_registers(dst, RETURN_REGISTER0);
                self.bind(done.p());
            }
            ValueRepresentation::Float64 => {
                self.load_float64(builtin_input_value, src);
                self.call_builtin_args_with_arg::<{ builtin::NewHeapNumber }, Ptr<XMMRegister>, _, TupleXMMRegister>(
                    builtin_input_value.p(),
                );
                self.move_2_registers(dst, RETURN_REGISTER0);
            }
            ValueRepresentation::HoleyFloat64 => {
                let mut load_undefined = Label::new();
                let mut done = Label::new();
                self.jump_if_hole_nan_operand(src, load_undefined.p(), LabelDistance::Near);
                self.jump_if_undefined_nan_operand(src, load_undefined.p(), LabelDistance::Near);
                self.load_float64(builtin_input_value, src);
                self.call_builtin_args_with_arg::<{ builtin::NewHeapNumber }, Ptr<XMMRegister>, _, TupleXMMRegister>(
                    builtin_input_value.p(),
                );
                self.move_2_registers(dst, RETURN_REGISTER0);
                self.jump(done.p(), LabelDistance::Far);
                self.bind(load_undefined.p());
                self.load_root(dst, RootIndex::UndefinedValue);
                self.bind(done.p());
            }
            ValueRepresentation::IntPtr => {
                let mut done = Label::new();
                rt::object!(temps = TemporaryRegisterScope::construct(self.p()));
                let scratch = temps.acquire_scratch();
                self.move_register_operand(scratch, src);
                self.smi_tag_int_ptr_and_jump_if_success(dst, scratch, done.p(), LabelDistance::Near);
                // If smi tagging fails, instead of bailing out (deopting), we change
                // representation to a HeapNumber.
                self.int_ptr_to_double(builtin_input_value, scratch);
                self.call_builtin_args_with_arg::<{ builtin::NewHeapNumber }, Ptr<XMMRegister>, _, TupleXMMRegister>(
                    builtin_input_value.p(),
                );
                self.move_2_registers(dst, RETURN_REGISTER0);
                self.bind(done.p());
            }
            ValueRepresentation::Tagged | ValueRepresentation::RawPtr | ValueRepresentation::None => {
                unreachable!();
            }
        }
    }

    pub unsafe fn test_type_of(
        &self,
        object: Register,
        literal: LiteralFlag,
        is_true: Ptr<Label>,
        true_distance: LabelDistance,
        fallthrough_when_true: bool,
        is_false: Ptr<Label>,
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
                rt::object!(temps = TemporaryRegisterScope::construct(self.p()));
                let scratch = temps.acquire_scratch();
                self.jump_if_smi(object, is_true, true_distance);
                self.compare_map_with_root(object, RootIndex::HeapNumberMap, scratch);
                self.branch_label(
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
                self.jump_if_smi(object, is_false, false_distance);
                self.check_js_any_is_string_and_branch(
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
                self.jump_if_smi(object, is_false, false_distance);
                self.branch_on_object_type(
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
                self.jump_if_root(object, RootIndex::TrueValue, is_true, true_distance);
                self.compare_root_register(object, RootIndex::FalseValue, ComparisonMode::Default);
                self.branch_label(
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
                self.jump_if_smi(object, is_false, false_distance);
                self.branch_on_object_type(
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
                rt::object!(temps = TemporaryRegisterScope::construct(self.p()));
                let map = temps.acquire_scratch();
                // Make sure `object` isn't a valid temp here, since we reuse it.
                rt::dcheck!(!TemporaryRegisterScopeBase::available(&*temps).has(object));
                self.jump_if_smi(object, is_false, false_distance);
                // Check it has the undetectable bit set and it is not null.
                self.load_map(map, object);
                self.test_uint8_and_jump_if_all_clear(
                    field_mem_operand(map, offset_of!(Map, bit_field) as i32),
                    BitField::<bool, 1, 1, u8>::MASK_BOOL,
                    is_false,
                    false_distance,
                );
                self.compare_root_register(object, RootIndex::NullValue, ComparisonMode::Default);
                self.branch_label(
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
                rt::object!(temps = TemporaryRegisterScope::construct(self.p()));
                let scratch = temps.acquire_scratch();
                self.jump_if_smi(object, is_false, false_distance);
                // Check if callable bit is set and not undetectable.
                self.load_map(scratch, object);
                self.branch_label(
                    self.is_callable_and_not_undetectable(scratch, scratch),
                    is_true,
                    true_distance,
                    fallthrough_when_true,
                    is_false,
                    false_distance,
                    fallthrough_when_false,
                );
            }
            LiteralFlag::Object => {
                rt::object!(temps = TemporaryRegisterScope::construct(self.p()));
                let scratch = temps.acquire_scratch();
                self.jump_if_smi(object, is_false, false_distance);
                // If the object is null then return true.
                self.jump_if_root(object, RootIndex::NullValue, is_true, true_distance);
                // Check if the object is a receiver type,
                self.load_map(scratch, object);
                self.compare_instance_type_and_jump_if(
                    scratch,
                    instance_types::FIRST_JS_RECEIVER_TYPE,
                    Condition::LESS_THAN,
                    is_false,
                    false_distance,
                );
                // ... and is not undefined (undetectable) nor callable.
                self.branch_label(
                    self.is_not_callable_nor_undetactable(scratch, scratch),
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
                    self.jump(is_false, false_distance);
                }
            }
        }
    }

    pub unsafe fn check_and_emit_deferred_write_barrier_field(
        &self,
        mut object: Register,
        mut offset: i32,
        mut value: Register,
        mut register_snapshot: RegisterSnapshot,
        mut value_is_compressed: ValueIsCompressed,
        value_can_be_smi: ValueCanBeSmi,
    ) {
        let mut done = ZoneLabelRef::from_maglev_assembler(self.p());
        let deferred_write_barrier = self
            .make_deferred_code_ref_2::<usize, u8, i32, RegisterSnapshot, u32, _, _, _, _, _>(
                Some(
                    |masm: *mut Self,
                     done: usize,
                     object: u8,
                     offset: i32,
                     value: u8,
                     register_snapshot: RegisterSnapshot,
                     value_type: u32| {
                        let masm = Ptr::new(masm);
                        let mut done: ZoneLabelRef = rt::same_bytes(done);
                        let mut object: Register = rt::same_bytes(object);
                        let mut value: Register = rt::same_bytes(value);
                        let value_type = ValueIsCompressed::from_raw(value_type);
                        if pointer_compression_is_enabled()
                            && matches!(value_type, ValueIsCompressed::ValueIsCompressed)
                        {
                            masm.decompress_tagged_register(value, value);
                        }
                        {
                            // Use the value as the scratch register if possible, since
                            // check_page_flag emits slightly better code when value == scratch.
                            rt::object!(temp = TemporaryRegisterScope::construct(masm));
                            let mut scratch = temp.acquire_scratch();
                            if value.ne(object.base) && !register_snapshot.live_registers.has(value) {
                                scratch = value;
                            }
                            masm.check_page_flag(
                                value,
                                scratch,
                                MemoryChunk::POINTERS_TO_HERE_ARE_INTERESTING_MASK.to_mask_type() as i32,
                                Condition::EQUAL,
                                done.deref(),
                                LabelDistance::Far,
                            );
                        }
                        let stub_object_reg = WriteBarrierDescriptor::object_register();
                        let slot_reg = WriteBarrierDescriptor::slot_address_register();
                        let saved = RegListBase::<Register>::new();
                        // The record_write stub promises to restore all allocatable registers,
                        // but not necessarily non-allocatable registers like temporaries. Make
                        // sure we're not trying to keep any non-allocatable registers alive.
                        check!(
                            register_snapshot.live_registers.sub(ALLOCATABLE_GENERAL_REGISTERS).is_empty(),
                            c"(register_snapshot.live_registers - kAllocatableGeneralRegisters) .is_empty()"
                        );
                        if object.ne(stub_object_reg.base) && register_snapshot.live_registers.has(stub_object_reg) {
                            saved.set(stub_object_reg);
                        }
                        if register_snapshot.live_registers.has(slot_reg) {
                            saved.set(slot_reg);
                        }
                        masm.push_all(saved);
                        {
                            rt::object!(temp = TemporaryRegisterScope::construct(masm));
                            if object.ne(stub_object_reg.base) {
                                // Move the object into the right register before setting the slot
                                // address, in case object == slot_reg and overridden by
                                // SetSlotAddress.
                                masm.move_2_registers(stub_object_reg, object);
                                object = stub_object_reg;
                            }
                            masm.set_slot_address_for_tagged_field(slot_reg, object, offset);
                        }
                        let save_fp_mode: SaveFPRegsMode = if !register_snapshot.live_double_registers.is_empty() {
                            SaveFPRegsMode::Save
                        } else {
                            SaveFPRegsMode::Ignore
                        };
                        masm.call_record_write_stub(object, slot_reg, save_fp_mode, StubCallMode::CallBuiltinPointer);
                        masm.pop_all(saved);
                        masm.jump(done.deref(), LabelDistance::Far);
                    },
                ),
                done.p(),
                object.p(),
                offset.p(),
                value.p(),
                register_snapshot.p(),
                value_is_compressed.p(),
            );
        self.maybe_jump_if_read_only_or_small_smi(value, done.deref());
        if !matches!(value_can_be_smi, ValueCanBeSmi::ValueCannotBeSmi) {
            self.jump_if_smi(value, done.deref(), LabelDistance::Far);
        }
        rt::object!(temp = TemporaryRegisterScope::construct(self.p()));
        let mut scratch = temp.acquire_scratch();
        self.check_page_flag(
            object,
            scratch,
            MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING_MASK.to_mask_type() as i32,
            Condition::NOT_EQUAL,
            deferred_write_barrier,
            LabelDistance::Far,
        );
        self.bind(done.deref());
    }

    pub unsafe fn check_and_emit_deferred_write_barrier_fixed_array_element(
        &self,
        mut object: Register,
        mut offset: Register,
        mut value: Register,
        mut register_snapshot: RegisterSnapshot,
        mut value_is_compressed: ValueIsCompressed,
        value_can_be_smi: ValueCanBeSmi,
    ) {
        let mut done = ZoneLabelRef::from_maglev_assembler(self.p());
        let deferred_write_barrier = self
            .make_deferred_code_ref_2::<usize, u8, u8, RegisterSnapshot, u32, _, _, _, _, _>(
                Some(
                    |masm: *mut Self,
                     done: usize,
                     object: u8,
                     offset: u8,
                     value: u8,
                     register_snapshot: RegisterSnapshot,
                     value_type: u32| {
                        let masm = Ptr::new(masm);
                        let mut done: ZoneLabelRef = rt::same_bytes(done);
                        let mut object: Register = rt::same_bytes(object);
                        let mut offset: Register = rt::same_bytes(offset);
                        let mut value: Register = rt::same_bytes(value);
                        let value_type = ValueIsCompressed::from_raw(value_type);
                        if pointer_compression_is_enabled()
                            && matches!(value_type, ValueIsCompressed::ValueIsCompressed)
                        {
                            masm.decompress_tagged_register(value, value);
                        }
                        {
                            // Use the value as the scratch register if possible, since
                            // check_page_flag emits slightly better code when value == scratch.
                            rt::object!(temp = TemporaryRegisterScope::construct(masm));
                            let mut scratch = temp.acquire_scratch();
                            if value.ne(object.base) && !register_snapshot.live_registers.has(value) {
                                scratch = value;
                            }
                            masm.check_page_flag(
                                value,
                                scratch,
                                MemoryChunk::POINTERS_TO_HERE_ARE_INTERESTING_MASK.to_mask_type() as i32,
                                Condition::EQUAL,
                                done.deref(),
                                LabelDistance::Far,
                            );
                        }
                        let stub_object_reg = WriteBarrierDescriptor::object_register();
                        let slot_reg = WriteBarrierDescriptor::slot_address_register();
                        let saved = RegListBase::<Register>::new();
                        // The record_write stub promises to restore all allocatable registers,
                        // but not necessarily non-allocatable registers like temporaries. Make
                        // sure we're not trying to keep any non-allocatable registers alive.
                        check!(
                            register_snapshot.live_registers.sub(ALLOCATABLE_GENERAL_REGISTERS).is_empty(),
                            c"(register_snapshot.live_registers - kAllocatableGeneralRegisters) .is_empty()"
                        );
                        if object.ne(stub_object_reg.base) && register_snapshot.live_registers.has(stub_object_reg) {
                            saved.set(stub_object_reg);
                        }
                        if register_snapshot.live_registers.has(slot_reg) {
                            saved.set(slot_reg);
                        }
                        masm.push_all(saved);
                        {
                            rt::object!(temp = TemporaryRegisterScope::construct(masm));
                            if offset.eq(stub_object_reg.base) || offset.eq(slot_reg.base) {
                                // Move the offset into a scratch register before setting up
                                // stub_object_reg or slot_reg, in case it aliases one of them and
                                // is clobbered by the write to them.
                                // TODO(leszeks): We could instead be smarter in
                                // set_slot_address_for_fixed_array_element and allow the slot_reg to
                                // alias either object or offset.
                                let mut scratch = temp.acquire_scratch();
                                masm.move_2_registers(scratch, offset);
                                offset = scratch;
                            }
                            if object.ne(stub_object_reg.base) {
                                // Move the object into the right register before setting the slot
                                // address, in case object == slot_reg and overridden by
                                // SetSlotAddress.
                                masm.move_2_registers(stub_object_reg, object);
                                object = stub_object_reg;
                            }
                            check!(!are_aliased(slot_reg, object, offset), c"!AreAliased(slot_reg, object, offset)");
                            masm.set_slot_address_for_fixed_array_element(slot_reg, object, offset);
                        }
                        let save_fp_mode: SaveFPRegsMode = if !register_snapshot.live_double_registers.is_empty() {
                            SaveFPRegsMode::Save
                        } else {
                            SaveFPRegsMode::Ignore
                        };
                        masm.call_record_write_stub(object, slot_reg, save_fp_mode, StubCallMode::CallBuiltinPointer);
                        masm.pop_all(saved);
                        masm.jump(done.deref(), LabelDistance::Far);
                    },
                ),
                done.p(),
                object.p(),
                offset.p(),
                value.p(),
                register_snapshot.p(),
                value_is_compressed.p(),
            );
        self.maybe_jump_if_read_only_or_small_smi(value, done.deref());
        if !matches!(value_can_be_smi, ValueCanBeSmi::ValueCannotBeSmi) {
            self.jump_if_smi(value, done.deref(), LabelDistance::Far);
        }
        rt::object!(temp = TemporaryRegisterScope::construct(self.p()));
        let mut scratch = temp.acquire_scratch();
        self.check_page_flag(
            object,
            scratch,
            MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING_MASK.to_mask_type() as i32,
            Condition::NOT_EQUAL,
            deferred_write_barrier,
            LabelDistance::Far,
        );
        self.bind(done.deref());
    }

    pub unsafe fn check_and_emit_deferred_trusted_pointer_write_barrier(
        &self,
        mut object: Register,
        mut offset: i32,
        mut value: Register,
        mut register_snapshot: RegisterSnapshot,
        mut tag: TrustedPointerTag,
    ) {
        let mut done = ZoneLabelRef::from_maglev_assembler(self.p());
        let deferred_write_barrier = self
            .make_deferred_code_ref_2::<usize, u8, i32, RegisterSnapshot, TrustedPointerTag, _, _, _, _, _>(
                Some(
                    |masm: *mut Self,
                     done: usize,
                     object: u8,
                     offset: i32,
                     value: u8,
                     register_snapshot: RegisterSnapshot,
                     tag: TrustedPointerTag| {
                        let masm = Ptr::new(masm);
                        let mut done: ZoneLabelRef = rt::same_bytes(done);
                        let mut object: Register = rt::same_bytes(object);
                        rt::same_bytes::<_, Register>(value);
                        let stub_object_reg = TrustedPointerWriteBarrierDescriptor::object_register();
                        let slot_reg = TrustedPointerWriteBarrierDescriptor::slot_address_register();
                        let tag_reg = TrustedPointerWriteBarrierDescriptor::trusted_pointer_tag_register();
                        let saved = RegListBase::<Register>::new();
                        if object.ne(stub_object_reg.base) && register_snapshot.live_registers.has(stub_object_reg) {
                            saved.set(stub_object_reg);
                        }
                        if register_snapshot.live_registers.has(slot_reg) {
                            saved.set(slot_reg);
                        }
                        if register_snapshot.live_registers.has(tag_reg) {
                            saved.set(tag_reg);
                        }
                        masm.push_all(saved);
                        if object.ne(stub_object_reg.base) {
                            masm.move_2_registers(stub_object_reg, object);
                            object = stub_object_reg;
                        }
                        masm.set_slot_address_for_tagged_field(slot_reg, object, offset);
                        masm.move_register_trusted_pointer_tag(tag_reg, tag);
                        let save_fp_mode: SaveFPRegsMode = if !register_snapshot.live_double_registers.is_empty() {
                            SaveFPRegsMode::Save
                        } else {
                            SaveFPRegsMode::Ignore
                        };
                        masm.call_builtin(Builtins::TrustedPointerBarrier(save_fp_mode));
                        masm.pop_all(saved);
                        masm.jump(done.deref(), LabelDistance::Far);
                    },
                ),
                done.p(),
                object.p(),
                offset.p(),
                value.p(),
                register_snapshot.p(),
                tag.p(),
            );
        self.jump_if_marking(deferred_write_barrier, LabelDistance::Far);
        self.bind(done.deref());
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
        &self,
        object: Register,
        offset: i32,
        value: Register,
        register_snapshot: RegisterSnapshot,
        value_is_compressed: ValueIsCompressed,
        value_can_be_smi: ValueCanBeSmi,
    ) {
        self.store_tagged_field_no_write_barrier(object, offset, value);
        self.check_and_emit_deferred_write_barrier_field(
            object,
            offset,
            value,
            register_snapshot,
            value_is_compressed,
            value_can_be_smi,
        );
    }

    pub unsafe fn store_trusted_pointer_field_with_write_barrier(
        &self,
        object: Register,
        offset: i32,
        value: Register,
        register_snapshot: RegisterSnapshot,
        tag: TrustedPointerTag,
    ) {
        self.store_trusted_pointer_field_no_write_barrier(object, offset, value);
        self.check_and_emit_deferred_trusted_pointer_write_barrier(object, offset, value, register_snapshot, tag);
    }

    /// The registers WriteBarrierDescriptor::object_register and
    /// WriteBarrierDescriptor::slot_address_register can be clobbered.
    pub unsafe fn store_fixed_array_element_with_write_barrier(
        &self,
        array: Register,
        index: Register,
        value: Register,
        register_snapshot: RegisterSnapshot,
    ) {
        if FlagValues::DEBUG_CODE.to_value() {
            let mut ok = Label::new();
            // Allow WeakHomomorphicFixedArray down this FixedArray path since it has
            // the same data start offset.
            const {
                assert!(
                    offset_of!(FixedArray, flexible_array_member_data) as i32
                        == offset_of!(WeakHomomorphicFixedArray, flexible_array_member_data) as i32
                )
            };
            self.jump_if_object_type(
                array,
                instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE,
                ok.p(),
                LabelDistance::Near,
            );
            self.assert_object_type(array, instance_types::FIXED_ARRAY_TYPE, AbortReason::UnexpectedInstanceType);
            self.bind(ok.p());
            self.compare_int32_and_assert_i32(
                index,
                0,
                Condition::GREATER_THAN_EQUAL,
                AbortReason::UnexpectedNegativeValue,
            );
        }
        self.store_fixed_array_element_no_write_barrier(array, index, value);
        self.check_and_emit_deferred_write_barrier_fixed_array_element(
            array,
            index,
            value,
            register_snapshot,
            ValueIsCompressed::ValueIsDecompressed,
            ValueCanBeSmi::ValueCanBeSmi,
        );
    }

    pub unsafe fn try_migrate_instance(
        &self,
        object: Register,
        register_snapshot: Ptr<RegisterSnapshot>,
        fail: Ptr<Label>,
    ) {
        let mut return_val: Register;
        {
            rt::scoped!(
                SaveRegisterStateForCall,
                save_register_state = SaveRegisterStateForCall::new(self.p(), *register_snapshot)
            );
            self.push::<_, PushAllHelper<Register>>(object);
            self.move_register_heap_object(CONTEXT_REGISTER, Handle_2::from_handle(self.native_context().object()));
            self.call_runtime(FunctionId::TryMigrateInstance);
            save_register_state.define_safepoint();
            // Make sure the return value is preserved across the live register
            // restoring pop all.
            return_val = RETURN_REGISTER0;
            rt::object!(temps = TemporaryRegisterScope::construct(self.p()));
            let scratch = temps.acquire_scratch();
            if register_snapshot.live_registers.has(return_val) {
                rt::dcheck!(!register_snapshot.live_registers.has(scratch));
                self.move_2_registers(scratch, return_val);
                return_val = scratch;
            }
        }
        // On failure, the returned value is Smi zero.
        self.compare_tagged_and_jump_if(return_val, Smi::zero(), Condition::EQUAL, fail, LabelDistance::Far);
    }

    pub unsafe fn try_migrate_instance_and_mark_map_as_migration_target(
        &self,
        object: Register,
        register_snapshot: Ptr<RegisterSnapshot>,
    ) {
        rt::scoped!(
            SaveRegisterStateForCall,
            save_register_state = SaveRegisterStateForCall::new(self.p(), *register_snapshot)
        );
        self.push::<_, PushAllHelper<Register>>(object);
        self.move_register_heap_object(CONTEXT_REGISTER, Handle_2::from_handle(self.native_context().object()));
        self.call_runtime(FunctionId::TryMigrateInstanceAndMarkMapAsMigrationTarget);
        save_register_state.define_safepoint();
    }

    pub unsafe fn reset_last_young_allocation(&self) {
        // DCHECK(v8_flags.verify_write_barriers);
        let last_young_allocation_address = ExternalReference::last_young_allocation_address(self.isolate);
        self.move_external_reference(last_young_allocation_address, 0);
    }
}

pub unsafe fn attempt_on_stack_replacement(
    masm: Ptr<MaglevAssembler>,
    no_code_for_osr: ZoneLabelRef,
    node: Ptr<ReduceInterruptBudgetForLoop>,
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
    masm.try_load_optimized_osr_code(
        scratch1,
        CodeKind::TURBOFAN_JS,
        scratch0,
        feedback_slot,
        deopt.p(),
        LabelDistance::Far,
    );
    // Case 2).
    masm.load_byte(scratch1, field_mem_operand(scratch0, offset_of!(FeedbackVector, osr_state) as i32));
    masm.decode_field::<{ DECODE_FIELD_SHIFT_U32 }, { DECODE_FIELD_MASK_U32 }>(scratch1);
    masm.jump_if_byte(
        Condition::UNSIGNED_LESS_THAN_EQUAL,
        scratch1,
        node.loop_depth(),
        no_code_for_osr.deref(),
        LabelDistance::Far,
    );
    // If tiering is already in progress wait.
    const { assert!(BitField::<bool, 1, 1, u8>::MASK_BOOL as i32 <= 0xff) };
    masm.test_uint8_and_jump_if_any_set(
        field_mem_operand(scratch0, offset_of!(FeedbackVector, flags) as i32),
        BitField::<bool, 1, 1, u8>::MASK_BOOL,
        no_code_for_osr.deref(),
        LabelDistance::Far,
    );
    {
        // The osr_urgency exceeds the current loop_depth, signaling an OSR
        // request. Call into runtime to compile.
        let snapshot = *NodeBase::register_snapshot(&*node);
        rt::dcheck!(!snapshot.live_registers.has(scratch1));
        rt::scoped!(SaveRegisterStateForCall, save_register_state = SaveRegisterStateForCall::new(masm, snapshot));
        masm.push::<_, PushAllHelper<TaggedSmi>>(Smi::from_int(node.osr_offset().to_int()));
        masm.move_register_heap_object(CONTEXT_REGISTER, Handle_2::from_handle(masm.native_context().object()));
        masm.call_runtime_with_num_args(FunctionId::CompileOptimizedOSRFromMaglev, 1);
        save_register_state.define_safepoint();
        masm.move_2_registers(scratch1, RETURN_REGISTER0);
    }
    // A `0` return value means there is no OSR code available yet. Continue
    // execution in Maglev, OSR code will be picked up once it exists and is
    // cached on the feedback vector.
    masm.compare_tagged_and_jump_if(
        scratch1,
        Smi::zero(),
        Condition::EQUAL,
        no_code_for_osr.deref(),
        LabelDistance::Far,
    );
    masm.bind(deopt.p());
    if V8_FLAGS.turbofan.to_value() {
        // None of the mutated input registers should be a register input into the
        // eager deopt info.
        // DCHECK_REGLIST_EMPTY(RegList{scratch0, scratch1} &
        //     GetGeneralRegistersUsedAsInputs(node->eager_deopt_info()));
        masm.emit_eager_deopt(node, DeoptimizeReason::PrepareForOnStackReplacement);
    } else {
        // Continue execution in Maglev. With TF disabled we cannot OSR and thus it
        // doesn't make sense to start the process. We do still perform all
        // remaining bookkeeping above though, to keep Maglev code behavior roughly
        // the same in both configurations.
        masm.jump(no_code_for_osr.deref(), LabelDistance::Far);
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
    attempt_on_stack_replacement(
        Ptr::new(p0),
        rt::same_bytes(p1),
        Ptr::new(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
        rt::same_bytes(p5),
    )
}

impl MaglevAssembler {
    pub unsafe fn try_on_stack_replacement(
        &self,
        mut node: Ptr<ReduceInterruptBudgetForLoop>,
        mut feedback_slot: FeedbackSlot,
    ) {
        rt::object!(temps = TemporaryRegisterScope::construct(self.p()));
        let mut scratch0 = temps.acquire();
        let mut scratch1 = temps.acquire();
        let osr_state = scratch1;
        self.move_register_heap_object(
            scratch0,
            Handle_2::from_handle(self.compilation_info().toplevel_compilation_unit().feedback().object()),
        );
        self.load_byte(osr_state, field_mem_operand(scratch0, offset_of!(FeedbackVector, osr_state) as i32));
        let mut no_code_for_osr = ZoneLabelRef::from_maglev_assembler(self.p());
        if V8_FLAGS.maglev_osr.to_value() {
            // In case we use maglev_osr, we need to explicitly know if there is
            // turbofan code waiting for us (i.e., ignore the
            // MaybeHasMaglevOsrCodeBit).
            self.decode_field::<{ DECODE_FIELD_SHIFT_U32_BIT_FIELD_UNION }, { DECODE_FIELD_MASK_U32_BIT_FIELD_UNION }>(
                osr_state,
            );
        }
        // The quick initial OSR check. If it passes, we proceed on to more
        // expensive OSR logic.
        self.compare_int32_and_jump_if_i32(osr_state, node.loop_depth(), Condition::UNSIGNED_GREATER_THAN, self.make_deferred_code_2::<Ptr<ZoneLabelRef>, Ptr<Register>, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32, _, _, _, _, _, Ptr<ReduceInterruptBudgetForLoop>, Register, FeedbackSlot>(Some(attempt_on_stack_replacement_plain), no_code_for_osr.p(), node.p(), scratch0.p(), scratch1.p(), feedback_slot.p()), LabelDistance::Far);
        self.bind(no_code_for_osr.deref());
    }
}
