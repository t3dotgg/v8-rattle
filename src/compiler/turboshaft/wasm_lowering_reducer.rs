// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-lowering-reducer.h

use crate::instance_types;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{eq_x_v, optional};
use crate::lib::tuple::{
    TupleObjectV, TupleObjectVWord32, TupleObjectVWord64, TupleStringV, TupleWasmFuncRefV, TupleWord32,
    TupleWord32ConstOrV, TupleWord32VBool, TupleWord32VObject, TupleWord64ConstOrV, TupleWord64VObject, tuple, tuple_5,
};
use crate::lib::utility::pair;
use crate::opaque::{CanThrowTag, SharedFlagTag};
use crate::src::base::logging::{unimplemented, unreachable};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::atomic_memory_order::{AtomicMemoryOrder, atomic_memory_order};
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint, OBJECT_ALIGNMENT, TAGGED_SIZE};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{TrapId, trap_id};
use crate::src::compiler::globals::{MINUS_ZERO_BITS, MemoryAccessKind};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, AssemblerWasmLoweringReducerMachineOptimizationReducer,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConditionWithHint, Construct, ControlFlowHelperIfState,
    Data, Destroy, EmitProjectionReducerWasmLoweringReducer, GraphEmitterWasmLoweringReducerMachineOptimizationReducer,
    GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer, Label, LabelBase, LabelBaseLikelyness,
    LabelBaseObjectWord32NoLoop, LabelBaseObjectWord64, LabelBaseWord32NoLoop, LabelBase_2, LabelObject, Label_2,
    LoopLabelObject, ReducerBase,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{WasmRefFunc, WasmRefFuncArguments};
use crate::src::compiler::turboshaft::copying_phase::{
    GraphVisitor,
    GraphVisitorStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer,
};
use crate::src::compiler::turboshaft::define_assembler_macros::goto_if_4;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVFloat64, ConstOrVWord32, ConstOrVWord64, EagerFrameState, None_, OpIndex, OptionalOpIndex, OptionalV,
    UntaggedUnionWord32, V, VByteArray, VWasmArray, WordWithBits,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::{Construct_3, MachineOptimizationReducer};
use crate::src::compiler::turboshaft::operations::{
    ArraySetOpKind, AtomicRMWOpBinOp, BranchOp, LoadOpKind, Operation, OperationT, StructGetOp, StructSetOpKind,
    WasmTypeCheckOp,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::runtime_call_descriptors::WasmExternConvertAnyArguments;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter, UniformReducerAdapterWasmLoweringReducer,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerWasmLoweringReducer;
use crate::src::compiler::wasm_compiler_definitions::{
    CHAR_WIDTH_BAILOUT_SENTINEL, CheckForNull, NullCheckStrategy, SubtypeCheckExactness, WasmTypeCheckConfig,
};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::memory_chunk::MemoryChunkFlag;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedIntegerArrayBase, PrimitiveArrayBase};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{
    IS_INDIRECT_STRING_MASK, STRING_ENCODING_MASK, STRING_REPRESENTATION_MASK, UNCACHED_EXTERNAL_STRING_MASK,
    kConsStringTag, kExternalStringTag, kSeqStringTag, kThinStringTag,
};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::{UnionHeapObject, UnionWasmCustomMap};
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::trap_handler::trap_handler::is_trap_handler_enabled;
use crate::src::wasm::struct_types::{ArrayType, StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    ModuleTypeIndex, ValueKind, ValueType, WASM_ANY_REF, WASM_EXN_REF, WASM_EXTERN_REF, WASM_I32, WASM_REF_I31,
    WASM_STRING_REF, generic_kind, is_null_kind,
};
use crate::src::wasm::wasm_constants::{
    INT31_MAX_VALUE, INT31_MIN_VALUE, MAX_STRUCT_FIELD_INDEX_FOR_IMPLICIT_NULL_CHECK, MINIMUM_SUPERTYPE_ARRAY_SIZE,
};
use crate::src::wasm::wasm_module::{TypeDefinition, WasmGlobal, WasmModule, get_subtyping_depth};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmCustomMapWrapper, WasmFuncRef, WasmStruct, WasmTrustedInstanceData, WasmTypeInfo,
};
use crate::src::wasm::wasm_subtyping::{is_heap_subtype_of, is_subtype_of_value_type};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer<Next> {
    pub base: Next,
    pub module: *const WasmModule,
    /// Wasm-in-JS inlining runs in the JS pipeline where we cannot use the
    /// trap handler. For these cases, `is_wasm()` ensures we use explicit checks.
    pub null_check_strategy: NullCheckStrategy,
}

impl<Next: Copy> WasmLoweringReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self)
    where
        Next: Construct_3,
        T: Data,
        Self: Asm<T>,
    {
        <Next as Construct_3>::construct(this as *mut Next);
        (*this).module = PipelineData::wasm_module(<T as Data>::data(<Self as Asm<T>>::asm(this)));
        (*this).null_check_strategy =
            if is_trap_handler_enabled() && PipelineData::is_wasm(<T as Data>::data(<Self as Asm<T>>::asm(this))) {
                NullCheckStrategy::TrapHandler
            } else {
                NullCheckStrategy::Explicit
            };
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        <Next as Destroy>::destroy(this as *mut Next);
    }

    #[inline]
    pub unsafe fn representation_for(this: *mut Self, type_: ValueType, is_signed: bool) -> MemoryRepresentation {
        match type_.base.kind() {
            ValueKind::I8 => {
                if is_signed {
                    MemoryRepresentation::int8()
                } else {
                    MemoryRepresentation::uint8()
                }
            }
            ValueKind::I16 => {
                if is_signed {
                    MemoryRepresentation::int16()
                } else {
                    MemoryRepresentation::uint16()
                }
            }
            ValueKind::I32 => {
                if is_signed {
                    MemoryRepresentation::int32()
                } else {
                    MemoryRepresentation::uint32()
                }
            }
            ValueKind::I64 => {
                if is_signed {
                    MemoryRepresentation::int64()
                } else {
                    MemoryRepresentation::uint64()
                }
            }
            ValueKind::F16 => MemoryRepresentation::float16(),
            ValueKind::F32 => MemoryRepresentation::float32(),
            ValueKind::F64 => MemoryRepresentation::float64(),
            ValueKind::S128 => MemoryRepresentation::simd128(),
            ValueKind::Ref | ValueKind::RefNull => MemoryRepresentation::any_tagged(),
            ValueKind::Void | ValueKind::Top | ValueKind::Bottom => unreachable!(),
        }
    }

    /// Same checks as reduce_wasm_type_check_rtt, jumping to {if_true} or {if_false}
    /// instead of producing a value.
    #[inline]
    pub unsafe fn branch_on_wasm_type_check_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) where
        Self: EmitWasmTypeCheckRtt<
                WasmLoweringReducerBranchOnWasmTypeCheckRttClosure<Next>,
                WasmLoweringReducerBranchOnWasmTypeCheckRttClosure_2<Next>,
            >,
    {
        <Self as EmitWasmTypeCheckRtt<
            WasmLoweringReducerBranchOnWasmTypeCheckRttClosure<Next>,
            WasmLoweringReducerBranchOnWasmTypeCheckRttClosure_2<Next>,
        >>::emit_wasm_type_check_rtt(
            this,
            object,
            rtt,
            config,
            false,
            WasmLoweringReducerBranchOnWasmTypeCheckRttClosure::<Next> { this_: this, if_true, if_false },
            WasmLoweringReducerBranchOnWasmTypeCheckRttClosure_2::<Next> { this_: this, if_true, if_false, hint },
        );
    }

    #[inline]
    pub unsafe fn reject_non_wasm_object(this: *mut Self, map: V<Map>, result_label: *mut Label<WordWithBits<32>>)
    where
        Self: EmitWasmObjectCheck<RejectNonWasmObjectClosure<Next>, RejectNonWasmObjectClosure<Next>>,
    {
        <Self as EmitWasmObjectCheck<RejectNonWasmObjectClosure<Next>, RejectNonWasmObjectClosure<Next>>>::emit_wasm_object_check(this, map, &mut RejectNonWasmObjectClosure::<Next> { this_: this, result_label });
    }

    #[inline]
    pub unsafe fn trap_on_non_wasm_object(this: *mut Self, map: V<Map>, frame_state: OptionalV<EagerFrameState>)
    where
        Self: EmitWasmObjectCheck<TrapOnNonWasmObjectClosure<Next>, TrapOnNonWasmObjectClosure<Next>>,
    {
        <Self as EmitWasmObjectCheck<TrapOnNonWasmObjectClosure<Next>, TrapOnNonWasmObjectClosure<Next>>>::emit_wasm_object_check(this, map, &mut TrapOnNonWasmObjectClosure::<Next> { this_: this, frame_state });
    }

    #[inline]
    pub unsafe fn null_checks_for_struct_op(
        this: *mut Self,
        null_check: CheckForNull,
        field_index: i32,
    ) -> pair<bool, bool> {
        let explicit_null_check = matches!(null_check, CheckForNull::WithNullCheck)
            && (matches!((*this).null_check_strategy, NullCheckStrategy::Explicit)
                || field_index > MAX_STRUCT_FIELD_INDEX_FOR_IMPLICIT_NULL_CHECK);
        let implicit_null_check = matches!(null_check, CheckForNull::WithNullCheck) && !explicit_null_check;
        pair::with_u1(explicit_null_check, implicit_null_check)
    }
}

impl<Next: Copy, T: Copy> Construct<T, (), (), (), (), ()> for WasmLoweringReducer<Next>
where
    Next: Construct_3,
    T: Data,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { WasmLoweringReducer::<Next>::construct::<T>(this) }
}

impl<Next: Copy> Destroy for WasmLoweringReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmLoweringReducer::<Next>::destroy(this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmLoweringReducerGlobalMode {
    Load,
    Store,
}

/// An early exit of a type check: when its condition is true (or false, if
/// {negated}), the result of the type check is {result_value}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EarlyExitConfig<Next> {
    pub negated: bool,
    pub result_value: bool,
    pub _of: std::marker::PhantomData<Next>,
}

impl WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerMachineOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerWasmLoweringReducerMachineOptimizationReducer
    }

    #[inline]
    pub unsafe fn reduce_global_get(
        this: *mut Self,
        instance: V<WasmTrustedInstanceData>,
        global: *const WasmGlobal,
    ) -> V<Any> {
        V::<Any>::from_op_index(Self::lower_global_set_or_get(
            this,
            instance,
            V::<Any>::from_op_index(OpIndex::invalid()),
            global,
            WasmLoweringReducerGlobalMode::Load,
        ))
    }

    #[inline]
    pub unsafe fn reduce_global_set(
        this: *mut Self,
        instance: V<WasmTrustedInstanceData>,
        value: V<Any>,
        global: *const WasmGlobal,
    ) -> OpIndex {
        Self::lower_global_set_or_get(this, instance, value, global, WasmLoweringReducerGlobalMode::Store)
    }

    #[inline]
    pub unsafe fn reduce_root_constant(this: *mut Self, index: RootIndex) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_root_register(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>), LoadOpKind::raw_aligned().immutable(), MemoryRepresentation::any_uncompressed_tagged(), IsolateData::root_slot_offset(index))
    }

    #[inline]
    pub unsafe fn reduce_is_root_constant(this: *mut Self, object: OpIndex, index: RootIndex) -> V<WordWithBits<32>> {
        if RootsTable::is_read_only(index) {
            let root = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::bitcast_word_ptr_to_tagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::uint_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, crate::static_roots::AddressOf(index) as usize)));
            return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::tagged_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, V::<UnionHeapObject>::from_op_index(object), V::<UnionHeapObject>::from_v_object(root));
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::tagged_equal(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>,
            V::<UnionHeapObject>::from_op_index(object),
            V::<UnionHeapObject>::from_v_heap_object(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::root_constant_with_index(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                index,
            )),
        )
    }

    #[inline]
    pub unsafe fn reduce_null(this: *mut Self, type_: ValueType) -> OpIndex {
        let index: RootIndex = if type_.base.use_wasm_null() { RootIndex::WasmNull } else { RootIndex::NullValue };
        Self::reduce_root_constant(this, index)
    }

    #[inline]
    pub unsafe fn reduce_is_null(this: *mut Self, object: OpIndex, type_: ValueType) -> V<WordWithBits<32>> {
        let index: RootIndex = if type_.base.use_wasm_null() { RootIndex::WasmNull } else { RootIndex::NullValue };
        Self::reduce_is_root_constant(this, object, index)
    }

    #[inline]
    pub unsafe fn reduce_assert_not_null(
        this: *mut Self,
        object: V<Object>,
        frame_state: OptionalV<EagerFrameState>,
        type_: ValueType,
        trap_id: TrapId,
    ) -> V<Object> {
        if trap_id == trap_id::TRAP_NULL_DEREFERENCE {
            if (*V8_FLAGS.p()).wasm_skip_null_checks.to_bool() {
                return object;
            }
            // Use an explicit null check if
            // (1) we cannot use trap handler or
            // (2) the object might be a Smi (anyref, externref, exnref) or
            // (3) null checks for the object's type must check for JS null.
            let use_explicit_check = matches!((*this).null_check_strategy, NullCheckStrategy::Explicit)
                || type_.base.can_be_i31()
                || is_subtype_of_value_type(
                    WASM_EXN_REF.as_non_null().base.to_value_type(),
                    type_.as_non_shared(),
                    (*this).module,
                )
                || !type_.base.use_wasm_null();
            if !use_explicit_check {
                let mut load_kind = LoadOpKind::trap_on_null();
                if *StrongAlias::<SharedFlagTag, bool>::to_bool(&type_.base.is_shared()) {
                    load_kind = load_kind.shared_base();
                }
                if !(*V8_FLAGS.p()).wasm_stringref.to_bool()
                    || !is_subtype_of_value_type(
                        WASM_STRING_REF.as_non_null().base.to_value_type(),
                        type_.as_non_shared(),
                        (*this).module,
                    )
                {
                    load_kind = load_kind.immutable();
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    object.base,
                    load_kind,
                    MemoryRepresentation::tagged_pointer(),
                    offset_of!(HeapObject, map) as i32,
                );
                return object;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, type_)), frame_state, trap_id);
        object
    }

    #[inline]
    pub unsafe fn reduce_rtt_canon(this: *mut Self, rtts: V<FixedArray>, type_index: ModuleTypeIndex) -> V<Map> {
        let map_offset = FixedArray::offset_of_data_start_fixed_array()
            .wrapping_add((type_index.base.index as i32).wrapping_mul(TAGGED_SIZE));
        V::from_op_index(
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                rtts.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::any_tagged(),
                map_offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<WordWithBits<32>> {
        if rtt.base.has_value() {
            Self::reduce_wasm_type_check_rtt(this, object, rtt, config)
        } else {
            Self::reduce_wasm_type_check_abstract(this, object, config)
        }
    }

    /// A type check whose only use is the branch ending its block (br_on_cast,
    /// br_on_cast_fail, or an `if` on a ref.test) is lowered directly into that
    /// branch, rather than into a Phi of the results of the different checks
    /// that the branch then tests: each comparison then ends up in the same block
    /// as the branch that uses it, which the InstructionSelector can combine.
    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_check(
        this: *mut Self,
        ig_index: V<WordWithBits<32>>,
        check: *const WasmTypeCheckOp,
    ) -> V<WordWithBits<32>> {
        if Self::should_lower_into_branch(this, ig_index.base, check) {
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapterWasmLoweringReducer::reduce_input_graph_wasm_type_check(
            this as *mut UniformReducerAdapterWasmLoweringReducer,
            ig_index.base,
            check,
        ))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        let check =
            Operation::try_cast::<WasmTypeCheckOp, { OperationT::<WasmTypeCheckOp>::OPCODE as u8 }>(Graph::get(
                AssemblerWasmLoweringReducerMachineOptimizationReducer::input_graph(Self::asm(this)),
                BranchOp::condition(branch).base,
            ));
        if check.is_null() || !Self::should_lower_into_branch(this, BranchOp::condition(branch).base, check) {
            return V::from_op_index(UniformReducerAdapterWasmLoweringReducer::reduce_input_graph_branch(
                this as *mut UniformReducerAdapterWasmLoweringReducer,
                ig_index.base,
                branch,
            ));
        }
        // The type check was skipped when visiting it.
        Self::branch_on_wasm_type_check_rtt(this, GraphVisitorStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer::map_to_new_graph_v_object(&raw mut (*Self::asm(this)).base_reducer_stack, WasmTypeCheckOp::object(check), -1), GraphVisitorStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer::map_to_new_graph_v_map(&raw mut (*Self::asm(this)).base_reducer_stack, WasmTypeCheckOp::rtt(check).value(), -1), (*check).config, GraphVisitorStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer::map_to_new_graph(&raw const (*Self::asm(this)).base_reducer_stack, (*branch).if_true), GraphVisitorStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer::map_to_new_graph(&raw const (*Self::asm(this)).base_reducer_stack, (*branch).if_false), (*branch).hint);
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        if rtt.base.has_value() {
            Self::reduce_wasm_type_cast_rtt(this, object, rtt, frame_state, config)
        } else {
            Self::reduce_wasm_type_cast_abstract(this, object, frame_state, config)
        }
    }

    #[inline]
    pub unsafe fn reduce_any_convert_extern(
        this: *mut Self,
        object: V<Object>,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        is_nullable: bool,
    ) -> V<Object> {
        rt::object!(
            end_label = Label::<Object>::construct_assembler_3(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            null_label = Label_2::construct_assembler_2(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            smi_label = Label_2::construct_assembler_2(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            int_to_smi_label = Label_2::construct_assembler_2(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            heap_number_label = Label_2::construct_assembler_2(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            custom_map_wrapper_label = Label_2::construct_assembler_2(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if is_nullable {
            goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, WASM_EXTERN_REF.base.to_value_type()), BranchHint::None), null_label);
        }
        goto_if_4!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_smi(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    object
                ),
                BranchHint::None
            ),
            smi_label
        );
        // We don't need to mark the object as potentially-shared because we put
        // TSan annotations on the any->extern conversion.
        goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, instance_types::HEAP_NUMBER_TYPE, StrongAlias::<SharedFlagTag, bool>::from_move(false)), BranchHint::None), heap_number_label);
        goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE, StrongAlias::<SharedFlagTag, bool>::from_move(false)), BranchHint::None), custom_map_wrapper_label);
        // For anything else, just pass through the value.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end_label, &tuple::<V<Object>>::from_u_2(object));
        if is_nullable {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, null_label, SourceLocation::current_if_debug()).parts();
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end_label, &tuple::<V<Object>>::from_u::<V<HeapObject>, HeapObject>(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, WASM_ANY_REF.base.to_value_type())));
        }
        // Canonicalize SMI.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, smi_label, SourceLocation::current_if_debug()).parts();
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end_label, &tuple::<V<Object>>::from_u_2(object));
        // Convert HeapNumber to SMI if possible.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, heap_number_label, SourceLocation::current_if_debug()).parts();
        let float_value = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_heap_number_value(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, V::<HeapNumber>::cast::<Object>(object));
        // Check range of float value.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVFloat64::from_v(float_value), ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::float64_constant_f64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, INT31_MIN_VALUE as f64))), BranchHint::None), end_label, &tuple::<V<Object>>::from_u_2(object));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::float64_constant_f64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, INT31_MAX_VALUE as f64)), ConstOrVFloat64::from_v(float_value)), BranchHint::None), end_label, &tuple::<V<Object>>::from_u_2(object));
        // Check if value is -0.
        let float_bits = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::bitcast_float64_to_word64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVFloat64::from_v(float_value));
        let is_minus_zero = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
        >::word64_equal(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>,
            ConstOrVWord64::from_v(float_bits),
            ConstOrVWord64::new(MINUS_ZERO_BITS as usize),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConditionWithHint::new(is_minus_zero, BranchHint::None), end_label, &tuple::<V<Object>>::from_u_2(object));
        // Check if value is integral.
        let int_value = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::truncate_float64_to_int32_overflow_undefined_2(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVFloat64::from_v(float_value));
        goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::float64_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVFloat64::from_v(float_value), ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::change_int32_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(int_value)))), BranchHint::None), int_to_smi_label);
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end_label, &tuple::<V<Object>>::from_u_2(object));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, int_to_smi_label, SourceLocation::current_if_debug()).parts();
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end_label, &tuple::<V<Object>>::from_u::<V<Smi>, Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::tag_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(int_value))));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, custom_map_wrapper_label, SourceLocation::current_if_debug()).parts();
        let custom_map = V::<WasmCustomMap>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
        >::load(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>,
            object.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmCustomMapWrapper, wrapped) as i32,
        ));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end_label, &tuple::<V<Object>>::from_u::<V<WasmCustomMap>, WasmCustomMap>(custom_map));
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label<Object>, TupleObjectV, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end_label, SourceLocation::current_if_debug()).parts().1;
        result
    }

    #[inline]
    pub unsafe fn reduce_extern_convert_any(this: *mut Self, object: V<Object>, is_nullable: bool) -> V<Object> {
        rt::object!(
            end = Label::<Object>::construct_assembler_3(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if is_nullable {
            {
                let mut state = rt::room!(
                    ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>
                );
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_end_if_wasm_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, &raw mut state);
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >::control_flow_helper_bind_if(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                                >,
                            ConditionWithHint::new(
                                AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                                >::is_null(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                                        >,
                                    object,
                                    WASM_ANY_REF.base.to_value_type(),
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end, &tuple::<V<Object>>::from_u::<V<HeapObject>, HeapObject>(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, WASM_EXTERN_REF.base.to_value_type())));
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_finish_if_block_wasm_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
        // TODO(jkummerow): Would be nice if we had type information to decide
        // which checks are necessary.
        // Perhaps move this lowering to the WasmGCTypedOptimizationReducer?
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object), BranchHint::None), end, &tuple::<V<Object>>::from_u_2(object));
        let maybe_shared = StrongAlias::<SharedFlagTag, bool>::from_move((*V8_FLAGS.p()).wasm_shared.to_bool());
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if_not::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, instance_types::WASM_CUSTOM_MAP_TYPE, maybe_shared), BranchHint::None), end, &tuple::<V<Object>>::from_u_2(object));
        // For WasmCustomMaps, fetch or allocate their JS wrapper.
        let maybe_wrapper = V::<Object>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
        >::load(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>,
            object.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmCustomMap, js_wrapper) as i32,
        ));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if_not::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, maybe_wrapper, WASM_EXTERN_REF.base.to_value_type()), BranchHint::False), end, &tuple::<V<Object>>::from_u_2(maybe_wrapper));
        let wrapper: V<JSObject> = if matches!(
            PipelineData::pipeline_kind(AssemblerWasmLoweringReducerMachineOptimizationReducer::data(Self::asm(this))),
            TurboshaftPipelineKind::Wasm
        ) {
            V::<JSObject>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::wasm_call_runtime(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, AssemblerWasmLoweringReducerMachineOptimizationReducer::phase_zone(Self::asm(this)), FunctionId::WasmExternConvertAny, initializer_list::<OpIndex> { __begin: &[object.base] as *const [OpIndex; 1] as *const OpIndex, __size: 1 }, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::no_context_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>), StrongAlias::<CanThrowTag, bool>::from_move(true)))
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::call_runtime_wasm_extern_convert_any(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::no_context_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>), &WasmExternConvertAnyArguments { object })
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end, &tuple::<V<Object>>::from_u::<V<JSObject>, JSObject>(wrapper));
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label<Object>, TupleObjectV, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end, SourceLocation::current_if_debug()).parts().1;
        result
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_annotation(this: *mut Self, value: V<Object>, type_: ValueType) -> V<Object> {
        // Remove type annotation operations as they are not needed any more.
        value
    }

    #[inline]
    pub unsafe fn reduce_struct_get(
        this: *mut Self,
        object: V<UnionWasmCustomMap>,
        frame_state: OptionalV<EagerFrameState>,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        is_signed: bool,
        null_check: CheckForNull,
        memory_order: optional<u8>,
    ) -> V<Any> {
        let pair { first: explicit_null_check, second: implicit_null_check } =
            Self::null_checks_for_struct_op(this, null_check, field_index);
        if explicit_null_check {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, V::<Object>::from_v_wasm_struct_union(object), WASM_ANY_REF.base.to_value_type())), frame_state, trap_id::TRAP_NULL_DEREFERENCE);
        }
        let mut load_kind: LoadOpKind =
            if implicit_null_check { LoadOpKind::trap_on_null() } else { LoadOpKind::tagged_base() };
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&StructTypeBase::is_shared(type_ as *const StructTypeBase)) {
            load_kind = load_kind.shared_base();
        }
        if field_index == StructGetOp::DESC_FIELD_INDEX {
            // Can't use {load_map_field} because that doesn't support specifying
            // {LoadOp::Kind::trap_on_null}.
            let map = V::<Map>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                object.base,
                load_kind.immutable(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(HeapObject, map) as i32,
            ));
            if *StrongAlias::<SharedFlagTag, bool>::to_bool(&StructTypeBase::is_shared(type_ as *const StructTypeBase))
            {
                unimplemented!();
            }
            if (*V8_FLAGS.p()).wasm_merged_descriptors.to_bool() {
                return V::from_v_map(map);
            }
            return V::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                map.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(Map, instance_descriptors) as i32,
            ));
        }
        if !StructTypeBase::mutability(type_ as *const StructTypeBase, field_index as u32) {
            load_kind = load_kind.immutable();
        }
        if memory_order.base.base.base.base.base.has_value() {
            // TODO(mliedtke): Support acquire release semantics if specified as the
            // memory order.
            load_kind = load_kind.atomic();
        }
        let repr = Self::representation_for(this, StructType::field(type_, field_index as u32), is_signed);
        V::from_op_index(
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                object.base,
                load_kind,
                repr,
                WasmStruct::field_offset(type_, field_index),
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_struct_set(
        this: *mut Self,
        object: V<UnionWasmCustomMap>,
        value: V<Any>,
        frame_state: OptionalV<EagerFrameState>,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        mut memory_order: optional<u8>,
        write_barrier: WriteBarrierKind,
        kind: StructSetOpKind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if eq_x_v(&raw const memory_order, &atomic_memory_order::ACQ_REL) {
            memory_order = optional::<u8>::from_v(atomic_memory_order::SEQ_CST);
        }
        let pair { first: explicit_null_check, second: implicit_null_check } =
            Self::null_checks_for_struct_op(this, null_check, field_index);
        if explicit_null_check {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, V::<Object>::from_v_wasm_struct_union(object), WASM_ANY_REF.base.to_value_type())), frame_state, trap_id::TRAP_NULL_DEREFERENCE);
        }
        let mut store_kind: LoadOpKind =
            if implicit_null_check { LoadOpKind::trap_on_null() } else { LoadOpKind::tagged_base() };
        if memory_order.base.base.base.base.base.has_value() {
            store_kind = store_kind.atomic();
        }
        let repr = Self::representation_for(this, StructType::field(type_, field_index as u32), true);
        // TODO(jkummerow): Be smarter when selecting the WriteBarrierKind:
        //  - if {value} is always an i31: NoWriteBarrier
        //  - if {value} is never an i31: PointerWriteBarrier
        // And apply the same logic to array_set.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::store_atomic_memory_order(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object.base, value.base, store_kind, repr, write_barrier, memory_order, WasmStruct::field_offset(type_, field_index), 0, matches!(kind, StructSetOpKind::Initialize), TRUSTED_POINTER_NULL_TAG);
        V::from_op_index(OpIndex::invalid())
    }

    #[inline]
    pub unsafe fn reduce_struct_atomic_rmw(
        this: *mut Self,
        object: V<UnionWasmCustomMap>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOpBinOp,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        memory_order: AtomicMemoryOrder,
    ) -> V<UntaggedUnionWord32> {
        let pair { first: explicit_null_check, second: implicit_null_check } =
            Self::null_checks_for_struct_op(this, null_check, field_index);
        if explicit_null_check {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                >::is_null(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    V::<Object>::from_v_wasm_struct_union(object),
                    WASM_ANY_REF.base.to_value_type(),
                )),
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let repr = Self::representation_for(this, StructType::field(type_, field_index as u32), false);
        let offset = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, WasmStruct::field_offset(type_, field_index).wrapping_sub(HEAP_OBJECT_TAG) as usize);
        let kind: MemoryAccessKind =
            if implicit_null_check { MemoryAccessKind::Trapping } else { MemoryAccessKind::Normal };
        if matches!(bin_op, AtomicRMWOpBinOp::CompareExchange) {
            V::<UntaggedUnionWord32>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::atomic_compare_exchange(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                V::<Any>::from_v_wasm_struct_union(object),
                offset,
                expected.value(),
                value,
                repr.to_register_representation(),
                repr,
                kind,
                RegisterRepresentation::tagged(),
            ))
        } else {
            V::<UntaggedUnionWord32>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::atomic_rmw(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                V::<Any>::from_v_wasm_struct_union(object),
                offset,
                value,
                bin_op,
                repr.to_register_representation(),
                repr,
                kind,
                RegisterRepresentation::tagged(),
            ))
        }
    }

    /// Converts the index of an array access for the address computation.
    /// The index is less than the array length, which is less than 2^30 (see
    /// {WasmArray::max_length}): the access passed its bounds check, or the
    /// check was removed because it was shown to succeed. So the zero and
    /// sign extensions of the index are equal (except with the test-only
    /// --wasm-skip-bounds-checks). We use the zero extension, as for memory32
    /// accesses: on x64 and arm64, 32-bit operations clear the upper half of
    /// registers, so it is usually free. On riscv64, loong64 and mips64, which
    /// keep 32-bit values sign-extended, it can cost an instruction.
    #[inline]
    pub unsafe fn array_index_to_int_ptr(this: *mut Self, index: V<WordWithBits<32>>) -> V<WordWithBits<64>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::change_uint32_to_uint_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, index)
    }

    #[inline]
    pub unsafe fn reduce_array_get(
        this: *mut Self,
        array: VWasmArray,
        index: V<WordWithBits<32>>,
        array_type: *const ArrayType,
        is_signed: bool,
        memory_order: optional<u8>,
        shared_base: StrongAlias<SharedFlagTag, bool>,
    ) -> V<Any> {
        let is_mutable = (*array_type).base.mutability();
        let mut load_kind = LoadOpKind::tagged_base();
        if !is_mutable {
            load_kind = load_kind.immutable();
        }
        if memory_order.base.base.base.base.base.has_value() {
            load_kind = load_kind.atomic();
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const shared_base) {
            load_kind = load_kind.shared_base();
        }
        V::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, array.base, OptionalOpIndex::from_op_index(Self::array_index_to_int_ptr(this, index).base), load_kind, Self::representation_for(this, (*array_type).element_type(), is_signed), WasmArray::header_size_with_is_shared((*array_type).base.is_shared()), (*array_type).element_type().base.value_kind_size_log2()))
    }

    #[inline]
    pub unsafe fn reduce_array_set(
        this: *mut Self,
        array: VWasmArray,
        index: V<WordWithBits<32>>,
        value: V<Any>,
        element_type: ValueType,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        mut memory_order: optional<u8>,
        write_barrier: WriteBarrierKind,
        kind: ArraySetOpKind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if eq_x_v(&raw const memory_order, &atomic_memory_order::ACQ_REL) {
            memory_order = optional::<u8>::from_v(atomic_memory_order::SEQ_CST);
        }
        let mut store_kind = LoadOpKind::tagged_base();
        if memory_order.base.base.base.base.base.has_value() {
            store_kind = store_kind.atomic();
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::store_optional_op_index_atomic_memory_order(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, array.base, OptionalOpIndex::from_op_index(Self::array_index_to_int_ptr(this, index).base), value.base, store_kind, Self::representation_for(this, element_type, true), write_barrier, memory_order, WasmArray::header_size_with_is_shared(is_shared), element_type.base.value_kind_size_log2(), matches!(kind, ArraySetOpKind::Initialize), TRUSTED_POINTER_NULL_TAG);
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_array_atomic_rmw(
        this: *mut Self,
        array: VWasmArray,
        index: V<WordWithBits<32>>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOpBinOp,
        element_type: ValueType,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        memory_order: AtomicMemoryOrder,
    ) -> OpIndex {
        let repr = Self::representation_for(this, element_type, false);
        let index_scaled = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word_ptr_shift_left(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord64::from_v(Self::array_index_to_int_ptr(this, index)), ConstOrVWord32::new(element_type.base.value_kind_size_log2() as u32));
        let offset = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word_ptr_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord64::from_v(index_scaled), ConstOrVWord64::new(WasmArray::header_size_with_is_shared(is_shared).wrapping_sub(HEAP_OBJECT_TAG) as usize));
        if matches!(bin_op, AtomicRMWOpBinOp::CompareExchange) {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::atomic_compare_exchange(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, V::<Any>::from_v_wasm_array_union(array), offset, expected.value(), value, repr.to_register_representation(), repr, MemoryAccessKind::Normal, RegisterRepresentation::tagged())
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::atomic_rmw(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                V::<Any>::from_v_wasm_array_union(array),
                offset,
                value,
                bin_op,
                repr.to_register_representation(),
                repr,
                MemoryAccessKind::Normal,
                RegisterRepresentation::tagged(),
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_array_length(
        this: *mut Self,
        array: VWasmArray,
        frame_state: OptionalV<EagerFrameState>,
        null_check: CheckForNull,
        shared_base: StrongAlias<SharedFlagTag, bool>,
    ) -> V<WordWithBits<32>> {
        let explicit_null_check = matches!(null_check, CheckForNull::WithNullCheck)
            && matches!((*this).null_check_strategy, NullCheckStrategy::Explicit);
        let implicit_null_check = matches!(null_check, CheckForNull::WithNullCheck)
            && matches!((*this).null_check_strategy, NullCheckStrategy::TrapHandler);
        if explicit_null_check {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, V::<Object>::from_v_wasm_array_union(array), WASM_ANY_REF.base.to_value_type())), frame_state, trap_id::TRAP_NULL_DEREFERENCE);
        }
        let mut load_kind: LoadOpKind = if implicit_null_check {
            LoadOpKind::trap_on_null().immutable()
        } else {
            LoadOpKind::tagged_base().immutable()
        };
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const shared_base) {
            load_kind = load_kind.shared_base();
        }
        V::from_op_index(
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                array.base,
                load_kind,
                Self::representation_for(this, WASM_I32.to_value_type(), true),
                offset_of!(WasmArray, length) as i32,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_array(
        this: *mut Self,
        rtt: V<Map>,
        length: V<WordWithBits<32>>,
        array_type: *const ArrayType,
    ) -> V<WasmArray> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_not(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>,
            ConstOrVWord32::from_v(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::uint32_less_than_or_equal(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                ConstOrVWord32::from_v(length),
                ConstOrVWord32::new(WasmArray::max_length(array_type) as u32),
            )),
            trap_id::TRAP_ARRAY_TOO_LARGE,
        );
        let element_type = (*array_type).element_type();
        let is_shared = (*array_type).base.is_shared();
        // round_up(length * value_size, OBJECT_ALIGNMENT) =
        //   RoundDown(length * value_size + OBJECT_ALIGNMENT - 1,
        //             OBJECT_ALIGNMENT);
        let padded_length = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
        >::word32_bitwise_and(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>,
            ConstOrVWord32::from_v(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::word32_add(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                >::word32_mul(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    ConstOrVWord32::from_v(length),
                    ConstOrVWord32::new(element_type.base.value_kind_size() as u32),
                )),
                ConstOrVWord32::new((OBJECT_ALIGNMENT - 1) as u32),
            )),
            ConstOrVWord32::new(-OBJECT_ALIGNMENT as u32),
        );
        let mut a = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::allocate::<WasmArray>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::change_uint32_to_uint_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(padded_length), ConstOrVWord32::new(WasmArray::header_size_with_is_shared(is_shared) as u32)))), if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared) { AllocationType::SharedOld } else { AllocationType::Young }, if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared) { AllocationAlignment::DoubleAligned } else { AllocationAlignment::TaggedAligned });
        // TODO(14108): The map and empty fixed array initialization should be an
        // immutable store.
        // not used for stores
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::initialize_field_field_access::<WasmArray>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, &raw mut a, &AccessBuilder::for_map(if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared) { WriteBarrierKind::MapWriteBarrier } else { WriteBarrierKind::NoWriteBarrier }, is_shared), V::<Any>::from_v_map(rtt));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::initialize_field_field_access::<WasmArray>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, &raw mut a, &AccessBuilder::for_js_object_properties_or_hash(), V::<Any>::from_v_heap_object(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::root_constant_with_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, RootIndex::EmptyFixedArray)));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::initialize_field_field_access::<WasmArray>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, &raw mut a, &AccessBuilder::for_wasm_array_length(), V::<Any>::from_v_word32_word_with_bits(length));
        // Note: Only the array header initialization is finished here, the elements
        // still need to be initialized by other code.
        let array = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::finish_initialization::<WasmArray>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, &raw mut a);
        array
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_struct(
        this: *mut Self,
        rtt: V<Map>,
        struct_type: *const StructType,
        type_index: ModuleTypeIndex,
    ) -> V<WasmStruct> {
        // Only the WasmAllocateDescriptorStruct builtin can allocate descriptors.
        let size = WasmStruct::size(struct_type);
        let mut s =
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::allocate::<
                WasmStruct,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                ConstOrVWord64::new(size as usize),
                if *StrongAlias::<SharedFlagTag, bool>::to_bool(&StructTypeBase::is_shared(
                    struct_type as *const StructTypeBase,
                )) {
                    AllocationType::SharedOld
                } else {
                    AllocationType::Young
                },
                if *StrongAlias::<SharedFlagTag, bool>::to_bool(&StructTypeBase::is_shared(
                    struct_type as *const StructTypeBase,
                )) {
                    AllocationAlignment::DoubleAligned
                } else {
                    AllocationAlignment::TaggedAligned
                },
            );
        // Objects allocated into old-space need a write barrier for initialization.
        // not used for stores
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::initialize_field_field_access::<WasmStruct>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, &raw mut s, &AccessBuilder::for_map(if *StrongAlias::<SharedFlagTag, bool>::to_bool(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) { WriteBarrierKind::MapWriteBarrier } else { WriteBarrierKind::NoWriteBarrier }, StructTypeBase::is_shared(struct_type as *const StructTypeBase)), V::<Any>::from_v_map(rtt));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::initialize_field_field_access::<WasmStruct>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, &raw mut s, &AccessBuilder::for_js_object_properties_or_hash(), V::<Any>::from_v_heap_object(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::root_constant_with_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, RootIndex::EmptyFixedArray)));
        // Note: Struct initialization isn't finished here, the user defined fields
        // still need to be initialized by other operations.
        let struct_value = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::finish_initialization::<WasmStruct>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, &raw mut s);
        struct_value
    }

    #[inline]
    pub unsafe fn reduce_wasm_ref_func(
        this: *mut Self,
        wasm_instance: V<WasmTrustedInstanceData>,
        function_index: u32,
    ) -> V<WasmFuncRef> {
        let func_refs = V::<FixedArray>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
        >::load(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>,
            wasm_instance.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::tagged_pointer(),
            WasmTrustedInstanceData::FUNC_REFS_OFFSET as i32,
        ));
        let maybe_func_ref = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
        >::load_fixed_array_element(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>,
            func_refs,
            function_index as i32,
        );
        rt::object!(
            done = Label::<WasmFuncRef>::construct_assembler_3(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_end_if_wasm_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >::control_flow_helper_bind_if(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                                >,
                            ConditionWithHint::new(
                                AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                                >::is_smi(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                                        >,
                                    maybe_func_ref,
                                ),
                                BranchHint::False,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                {
                    let from_builtin = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >::call_wasm_builtin::<*const WasmRefFuncArguments, WasmFuncRef, WasmRefFunc>(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                            >,
                        &WasmRefFuncArguments {
                            wasm_instance,
                            function_index: AssemblerOpInterface::<
                                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                            >::word32_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                                    >,
                                function_index,
                            ),
                        },
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label<WasmFuncRef>, *const tuple<V<WasmFuncRef>>, tuple<V<WasmFuncRef>>, tuple<V<WasmFuncRef>>, LabelBase<false, WasmFuncRef>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, done, &tuple::<V<WasmFuncRef>>::from_u_2(from_builtin));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >::control_flow_helper_bind_else(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                                >,
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label<WasmFuncRef>, *const tuple<V<WasmFuncRef>>, tuple<V<WasmFuncRef>>, tuple<V<WasmFuncRef>>, LabelBase<false, WasmFuncRef>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, done, &tuple::<V<WasmFuncRef>>::from_u_2(V::<WasmFuncRef>::cast::<Object>(maybe_func_ref)));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_finish_if_block_wasm_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let result_value = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label<WasmFuncRef>, TupleWasmFuncRefV, LabelBase<false, WasmFuncRef>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, done, SourceLocation::current_if_debug()).parts().1;
        result_value
    }

    #[inline]
    pub unsafe fn reduce_string_as_wtf16(this: *mut Self, string: V<String>) -> V<String> {
        rt::object!(
            done = Label::<String>::construct_assembler_3(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_instance_type_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, V::<Object>::from_v_string(string), StrongAlias::<SharedFlagTag, bool>::from_move(false)));
        let string_representation = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
        >::word32_bitwise_and(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>,
            ConstOrVWord32::from_v(instance_type),
            ConstOrVWord32::new(STRING_REPRESENTATION_MASK),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if::<Label<String>, *const tuple<V<String>>, tuple<V<String>>, tuple<V<String>>, LabelBase<false, String>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(string_representation), ConstOrVWord32::new(kSeqStringTag)), BranchHint::None), done, &tuple::<V<String>>::from_u_2(string));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label<String>, *const tuple<V<String>>, tuple<V<String>>, tuple<V<String>>, LabelBase<false, String>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, done, &tuple::<V<String>>::from_u_2(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::wasm_call_builtin_through_jumptable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, &tuple::<V<String>>::from_u_2(string))));
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label<String>, TupleStringV, LabelBase<false, String>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, done, SourceLocation::current_if_debug()).parts().1;
        result
    }

    #[inline]
    pub unsafe fn reduce_string_prepare_for_get_code_unit(this: *mut Self, original_string: V<Object>) -> OpIndex {
        // string
        // instance type
        // offset
        rt::object!(dispatch = LoopLabelObject::construct(Self::asm(this), SourceLocation::current_if_debug()));
        // string
        // instance type
        // offset
        rt::object!(
            direct_string = LabelObject::<WordWithBits<32>>::construct(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // These values will be used to replace the original node's projections.
        // The first, "string", is either a SeqString or Tagged<Smi>(0) (in case of
        // external string). Notably this makes it GC-safe: if that string moves,
        // this pointer will be updated accordingly. The second, "offset", has full
        // register width so that it can be used to store external pointers: for
        // external strings, we add up the character backing store's base address
        // and any slice offset. The third, "character width", is a shift width,
        // i.e. it is 0 for one-byte strings, 1 for two-byte strings,
        // CHAR_WIDTH_BAILOUT_SENTINEL for uncached external strings (for which
        // "string"/"offset" are invalid and unusable).
        // string
        // offset
        // character width
        rt::object!(
            done = LabelObject::<WordWithBits<64>>::construct(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let original_type = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_instance_type_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, original_string, StrongAlias::<SharedFlagTag, bool>::from_move(false)));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_loop_label_ref::<LoopLabelObject, *const TupleWord32ConstOrV, TupleWord32VObject, TupleWord32ConstOrV>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, dispatch, &TupleWord32ConstOrV::with_u_word32(original_string, original_type, 0));
        let (mut run_loop_672, string, instance_type, offset) = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
        >::control_flow_helper_bind_loop::<
            LoopLabelObject,
            TupleObjectVWord32,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>,
            dispatch,
            SourceLocation::current_if_debug(),
        )
        .parts();
        while run_loop_672 {
            {
                rt::object!(
                    thin_string = Label_2::construct_assembler_2(
                        Self::asm(this),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                rt::object!(
                    cons_string = Label_2::construct_assembler_2(
                        Self::asm(this),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if::<LabelObject<WordWithBits<32>>, *const TupleWord32ConstOrV, TupleWord32VObject, TupleWord32ConstOrV, LabelBaseObjectWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(IS_INDIRECT_STRING_MASK))), ConstOrVWord32::new(IS_DIRECT_STRING_TAG as u32)), BranchHint::None), direct_string, &TupleWord32ConstOrV::with_u_object(string, instance_type, offset));
                // Handle indirect strings.
                let string_representation = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                >::word32_bitwise_and(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    ConstOrVWord32::from_v(instance_type),
                    ConstOrVWord32::new(STRING_REPRESENTATION_MASK),
                );
                goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(string_representation), ConstOrVWord32::new(kThinStringTag)), BranchHint::None), thin_string);
                goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(string_representation), ConstOrVWord32::new(kConsStringTag)), BranchHint::None), cons_string);
                // Sliced string.
                let new_offset = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(offset), ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::untag_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_field::<Smi>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, string, &AccessBuilder::for_sliced_string_offset()))));
                let parent = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                >::load_field::<Object>(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    string,
                    &AccessBuilder::for_sliced_string_parent(),
                );
                let parent_type = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_instance_type_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, parent, StrongAlias::<SharedFlagTag, bool>::from_move(false)));
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_loop_label_ref::<LoopLabelObject, *const TupleWord32ConstOrV, TupleWord32VObject, TupleWord32ConstOrV>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, dispatch, &TupleWord32ConstOrV::with_u_object(parent, parent_type, new_offset));
                // Thin string.
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, thin_string, SourceLocation::current_if_debug()).parts();
                let actual = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                >::load_field::<Object>(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    string,
                    &AccessBuilder::for_thin_string_actual(),
                );
                let actual_type = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_instance_type_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, actual, StrongAlias::<SharedFlagTag, bool>::from_move(false)));
                // ThinStrings always reference (internalized) direct strings.
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<LabelObject<WordWithBits<32>>, *const TupleWord32ConstOrV, TupleWord32VObject, TupleWord32ConstOrV, LabelBaseObjectWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, direct_string, &TupleWord32ConstOrV::with_u_object(actual, actual_type, offset));
                // Flat cons string. (Non-flat cons strings are ruled out by
                // string.as_wtf16.)
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, cons_string, SourceLocation::current_if_debug()).parts();
                let first = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                >::load_field::<Object>(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    string,
                    &AccessBuilder::for_cons_string_first(),
                );
                let first_type = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_instance_type_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, first, StrongAlias::<SharedFlagTag, bool>::from_move(false)));
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_loop_label_ref::<LoopLabelObject, *const TupleWord32ConstOrV, TupleWord32VObject, TupleWord32ConstOrV>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, dispatch, &TupleWord32ConstOrV::with_u_object(first, first_type, offset));
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_end_loop::<LoopLabelObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, dispatch);
            run_loop_672 = false;
        }
        {
            let (_, string, instance_type, offset) = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::control_flow_helper_bind::<
                LabelObject<WordWithBits<32>>,
                TupleObjectVWord32,
                LabelBaseObjectWord32NoLoop,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                direct_string,
                SourceLocation::current_if_debug(),
            )
            .parts();
            let is_onebyte = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::word32_bitwise_and(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                ConstOrVWord32::from_v(instance_type),
                ConstOrVWord32::new(STRING_ENCODING_MASK),
            );
            // Char width shift is 1 - (is_onebyte).
            let charwidth_shift = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::word32_sub(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                ConstOrVWord32::new(1),
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                >::word32_shift_right_logical(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    ConstOrVWord32::from_v(is_onebyte),
                    ConstOrVWord32::new(3),
                )),
            );
            rt::object!(
                external = Label_2::construct_assembler_2(
                    Self::asm(this),
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            let string_representation = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::word32_bitwise_and(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                ConstOrVWord32::from_v(instance_type),
                ConstOrVWord32::new(STRING_REPRESENTATION_MASK),
            );
            goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(string_representation), ConstOrVWord32::new(kExternalStringTag)), BranchHint::None), external);
            // Sequential string.
            let chars_start_offset = AccessBuilder::for_seq_one_byte_string_character().header_size;
            let final_offset = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::word32_add(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                ConstOrVWord32::new(chars_start_offset.wrapping_sub(HEAP_OBJECT_TAG) as u32),
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                >::word32_shift_left(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    ConstOrVWord32::from_v(offset),
                    ConstOrVWord32::from_v(charwidth_shift),
                )),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<LabelObject<WordWithBits<64>>, *const TupleWord64ConstOrV, TupleWord64VObject, TupleWord64ConstOrV, LabelBaseObjectWord64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, done, &{
                let a = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::change_int32_to_int_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(final_offset));
                TupleWord64ConstOrV::with_u_object(string, a, charwidth_shift)
            });
            // External string.
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, external, SourceLocation::current_if_debug()).parts();
            // offset
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if::<LabelObject<WordWithBits<64>>, *const TupleWord64ConstOrV, TupleWord64VObject, TupleWord64ConstOrV, LabelBaseObjectWord64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(UNCACHED_EXTERNAL_STRING_MASK)), BranchHint::None), done, &TupleWord64ConstOrV::with_u_word64_object(string, 0, CHAR_WIDTH_BAILOUT_SENTINEL));
            let field_access = AccessBuilder::for_external_string_resource_data();
            let resource = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_external_pointer_from_object(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, string, field_access.offset, field_access.external_pointer_tag);
            let shifted_offset = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::word32_shift_left(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                ConstOrVWord32::from_v(offset),
                ConstOrVWord32::from_v(charwidth_shift),
            );
            let final_offset_external = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::word_ptr_add(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                ConstOrVWord64::from_v(resource),
                ConstOrVWord64::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                >::change_int32_to_int_ptr(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    ConstOrVWord32::from_v(shifted_offset),
                )),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<LabelObject<WordWithBits<64>>, *const TupleWord64ConstOrV, TupleWord64VObject, TupleWord64ConstOrV, LabelBaseObjectWord64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, done, &TupleWord64ConstOrV::with_u_word64_smi(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::smi_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, Smi::from_int(0)), final_offset_external, charwidth_shift));
        }
        let (_, base, final_offset, charwidth_shift) = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
        >::control_flow_helper_bind::<
            LabelObject<WordWithBits<64>>,
            TupleObjectVWord64,
            LabelBaseObjectWord64,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>,
            done,
            SourceLocation::current_if_debug(),
        )
        .parts();
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::make_tuple_initializer_list(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, initializer_list::<V<Any>> { __begin: &[V::<Any>::from_v_object(base), V::<Any>::from_v_word64_word_with_bits(final_offset), V::<Any>::from_v_word32_word_with_bits(charwidth_shift)] as *const [V<Any>; 3] as *const V<Any>, __size: 3 }).base
    }

    #[inline]
    pub unsafe fn object_is_unshared(this: *mut Self, object: V<HeapObject>) -> V<WordWithBits<32>> {
        let flags = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_page_flags(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object);
        let is_shared = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word_ptr_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord64::from_v(flags), ConstOrVWord64::new(MemoryChunkFlag::IN_WRITABLE_SHARED_SPACE as usize));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word_ptr_equal(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>,
            ConstOrVWord64::from_v(is_shared),
            ConstOrVWord64::new(0),
        )
    }

    #[inline]
    pub unsafe fn reject_shared_wasm_objects_if_unshared(
        this: *mut Self,
        object: V<HeapObject>,
        config: WasmTypeCheckConfig,
        result_label: *mut Label<WordWithBits<32>>,
    ) {
        if !(*V8_FLAGS.p()).wasm_shared.to_bool()
            || *StrongAlias::<SharedFlagTag, bool>::to_bool(&config.to.base.is_shared())
            || *StrongAlias::<SharedFlagTag, bool>::to_bool(&config.from.base.is_shared())
            || !config.from.base.is_reference_to(generic_kind::ANY)
        {
            return;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if_not::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConditionWithHint::new(Self::object_is_unshared(this, object), BranchHint::True), result_label, &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, 0)));
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check_abstract(
        this: *mut Self,
        object: V<Object>,
        config: WasmTypeCheckConfig,
    ) -> V<WordWithBits<32>> {
        let object_can_be_i31 = config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::EXTERN);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base = StrongAlias::<SharedFlagTag, bool>::from_move(
            (*V8_FLAGS.p()).wasm_shared.to_bool()
                && *StrongAlias::<SharedFlagTag, bool>::to_bool(&config.from.base.is_shared()),
        );
        let mut result = V::<WordWithBits<32>>::new();
        rt::object!(
            end_label = Label::<WordWithBits<32>>::construct_assembler_3(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let to_kind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check. They need no control flow.
            if is_null_kind(to_kind) {
                result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, config.from);
                break 'once;
            }
            let only_needs_not_smi_check = !config.to.base.can_be_i31()
                && is_heap_subtype_of(config.from.as_non_i31().heap_type(), config.to.heap_type(), (*this).module);
            // Null checks performed by any other type check need control flow. We can
            // skip the null check if success is determined by a Smi check.
            if config.from.base.is_nullable()
                && !WASM_REF_I31.base.eq(config.to)
                && !(only_needs_not_smi_check && config.to.base.is_nullable())
            {
                let result_2: i32 = if config.to.base.is_nullable() { 1 } else { 0 };
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, config.from), BranchHint::False), end_label, &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, result_2)));
            }
            // i31 is special in that the Smi check is the last thing to do.
            if to_kind == generic_kind::I31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                result = if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object)
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, 0)
                };
                break 'once;
            }
            if only_needs_not_smi_check {
                result = if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object)), ConstOrVWord32::new(0))
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, 1)
                };
                break 'once;
            }
            if object_can_be_i31 {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object), BranchHint::False), end_label, &tuple::<ConstOrVWord32>::from_u_i32(if config.to.base.can_be_i31() { 1 } else { 0 }));
            }
            if to_kind == generic_kind::EQ {
                Self::reject_shared_wasm_objects_if_unshared(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    end_label,
                );
                // TODO(jkummerow): Here and elsewhere in this file, use
                // {LoadImmutableMapField} whenever the input is guaranteed to be a
                // Wasm object (i.e. not a string).
                Self::reject_non_wasm_object(this, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, V::<Object>::from_v_heap_object(V::<HeapObject>::cast::<Object>(object)), StrongAlias::<SharedFlagTag, bool>::from_move(false)), end_label);
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end_label, &tuple::<ConstOrVWord32>::from_u_i32(1));
                break 'once;
            }
            if to_kind == generic_kind::ARRAY {
                Self::reject_shared_wasm_objects_if_unshared(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    end_label,
                );
                result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, instance_types::WASM_ARRAY_TYPE, shared_base);
                break 'once;
            }
            if to_kind == generic_kind::STRUCT {
                Self::reject_shared_wasm_objects_if_unshared(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    end_label,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, instance_types::WASM_STRUCT_TYPE, shared_base), BranchHint::True), end_label, &tuple::<ConstOrVWord32>::from_u_i32(1));
                // Only the first access to an object needs to set the right
                // right {shared_base} as long as that's only used for TSan, but let's
                // be consistent and future-proof.
                result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, instance_types::WASM_CUSTOM_MAP_TYPE, shared_base);
                break 'once;
            }
            if to_kind == generic_kind::STRING || to_kind == generic_kind::EXTERN_STRING {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_instance_type_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, shared_base));
                result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::uint32_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(instance_types::FIRST_NONSTRING_TYPE as u32));
                break 'once;
            }
            unreachable!();
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end_label, &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(result));
        let final_result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label<WordWithBits<32>>, TupleWord32VBool, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end_label, SourceLocation::current_if_debug()).parts().1;
        final_result
    }

    #[inline]
    pub unsafe fn trap_on_shared_wasm_objects_if_unshared(
        this: *mut Self,
        object: V<HeapObject>,
        config: WasmTypeCheckConfig,
        frame_state: OptionalV<EagerFrameState>,
    ) {
        if !(*V8_FLAGS.p()).wasm_shared.to_bool()
            || *StrongAlias::<SharedFlagTag, bool>::to_bool(&config.to.base.is_shared())
            || *StrongAlias::<SharedFlagTag, bool>::to_bool(&config.from.base.is_shared())
            || !config.from.base.is_reference_to(generic_kind::ANY)
        {
            return;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_not_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(Self::object_is_unshared(this, object)), frame_state, trap_id::TRAP_ILLEGAL_CAST);
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast_abstract(
        this: *mut Self,
        object: V<Object>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        let object_can_be_i31 = config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::EXTERN);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base = StrongAlias::<SharedFlagTag, bool>::from_move(
            (*V8_FLAGS.p()).wasm_shared.to_bool()
                && *StrongAlias::<SharedFlagTag, bool>::to_bool(&config.from.base.is_shared()),
        );
        rt::object!(
            end_label = Label_2::construct_assembler_2(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let to_kind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check.
            if is_null_kind(to_kind) {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_not_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, config.from)), frame_state, trap_id::TRAP_ILLEGAL_CAST);
                break 'once;
            }
            let only_needs_not_smi_check = !config.to.base.can_be_i31()
                && is_heap_subtype_of(config.from.as_non_i31().heap_type(), config.to.heap_type(), (*this).module);
            // Null checks performed by any other type cast can only be skipped if
            // a Smi check is the only operation we'll need.
            if config.from.base.is_nullable()
                && !WASM_REF_I31.base.eq(config.to)
                && !(only_needs_not_smi_check && config.to.base.is_nullable())
            {
                let is_null = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                >::is_null(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    object,
                    config.from,
                );
                if config.to.base.is_nullable() {
                    goto_if_4!(this, ConditionWithHint::new(is_null, BranchHint::False), end_label);
                } else if !(*V8_FLAGS.p()).wasm_skip_null_checks.to_bool() {
                    // TODO(jkummerow): Consider using a trapping map load instead, and
                    // adjusting its message to be "illegal cast" instead of "null deref".
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(is_null), frame_state, trap_id::TRAP_ILLEGAL_CAST);
                }
            }
            if to_kind == generic_kind::I31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                let success: V<WordWithBits<32>> = if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object)
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, 0)
                };
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_not_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(success), frame_state, trap_id::TRAP_ILLEGAL_CAST);
                break 'once;
            }
            if only_needs_not_smi_check {
                if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object)), frame_state, trap_id::TRAP_ILLEGAL_CAST);
                }
                break 'once;
            }
            if object_can_be_i31 {
                if config.to.base.can_be_i31() {
                    goto_if_4!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                            >::is_smi(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                                    >,
                                object
                            ),
                            BranchHint::False
                        ),
                        end_label
                    );
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object)), frame_state, trap_id::TRAP_ILLEGAL_CAST);
                }
            }
            if to_kind == generic_kind::EQ {
                Self::trap_on_shared_wasm_objects_if_unshared(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    frame_state,
                );
                Self::trap_on_non_wasm_object(this, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, V::<Object>::from_v_heap_object(V::<HeapObject>::cast::<Object>(object)), shared_base), frame_state);
                break 'once;
            }
            if to_kind == generic_kind::ARRAY {
                Self::trap_on_shared_wasm_objects_if_unshared(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    frame_state,
                );
                // Same as above.
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_not_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, instance_types::WASM_ARRAY_TYPE, shared_base)), frame_state, trap_id::TRAP_ILLEGAL_CAST);
                break 'once;
            }
            if to_kind == generic_kind::STRUCT {
                Self::trap_on_shared_wasm_objects_if_unshared(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    frame_state,
                );
                rt::object!(
                    fallthrough = Label_2::construct_assembler_2(
                        Self::asm(this),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, instance_types::WASM_STRUCT_TYPE, shared_base), BranchHint::True), fallthrough);
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_not_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, instance_types::WASM_CUSTOM_MAP_TYPE, shared_base)), frame_state, trap_id::TRAP_ILLEGAL_CAST);
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, fallthrough, rt::zeroed!(tuple_5));
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, fallthrough, SourceLocation::current_if_debug()).parts();
                break 'once;
            }
            if to_kind == generic_kind::STRING || to_kind == generic_kind::EXTERN_STRING {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_instance_type_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, shared_base));
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_not_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::uint32_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(instance_types::FIRST_NONSTRING_TYPE as u32))), frame_state, trap_id::TRAP_ILLEGAL_CAST);
                break 'once;
            }
            unreachable!();
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end_label, rt::zeroed!(tuple_5));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end_label, SourceLocation::current_if_debug()).parts();
        object
    }

    #[inline]
    pub unsafe fn load_immediate_super_rtt(this: *mut Self, map: V<Map>) -> V<Object> {
        V::<Object>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
        >::load(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>,
            map.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(Map, dependent_code) as i32,
        ))
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        rt::object!(
            end_label = Label_2::construct_assembler_2(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // TODO(jkummerow): Consider using a trapping map load instead of the null
        // check, and adjusting its message to be "illegal cast" instead of "null
        // deref".
        Self::emit_wasm_type_check_rtt::<
            WasmLoweringReducerReduceWasmTypeCastRttClosure<
                MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
            >,
            WasmLoweringReducerReduceWasmTypeCastRttClosure_2<
                MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
            >,
        >(
            this,
            object,
            rtt.value(),
            config,
            (*V8_FLAGS.p()).wasm_skip_null_checks.to_bool(),
            WasmLoweringReducerReduceWasmTypeCastRttClosure::<
                MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
            > {
                this_: this,
                frame_state,
                end_label,
            },
            WasmLoweringReducerReduceWasmTypeCastRttClosure_2::<
                MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
            > {
                this_: this,
                frame_state,
                end_label,
            },
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end_label, SourceLocation::current_if_debug()).parts();
        object
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<WordWithBits<32>> {
        rt::object!(
            end_label = Label::<WordWithBits<32>>::construct_assembler_3(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        Self::emit_wasm_type_check_rtt::<
            WasmLoweringReducerReduceWasmTypeCheckRttClosure<
                MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
            >,
            WasmLoweringReducerReduceWasmTypeCheckRttClosure_2<
                MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
            >,
        >(
            this,
            object,
            rtt.value(),
            config,
            false,
            WasmLoweringReducerReduceWasmTypeCheckRttClosure::<
                MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
            > {
                this_: this,
                end_label,
            },
            WasmLoweringReducerReduceWasmTypeCheckRttClosure_2::<
                MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
            > {
                this_: this,
                end_label,
            },
        );
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_bind::<Label<WordWithBits<32>>, TupleWord32VBool, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, end_label, SourceLocation::current_if_debug()).parts().1;
        result
    }

    #[inline]
    pub unsafe fn should_lower_into_branch(this: *mut Self, ig_index: OpIndex, check: *const WasmTypeCheckOp) -> bool {
        if !WasmTypeCheckOp::rtt(check).base.has_value() || !(*check).base.base.saturated_use_count.is(1) {
            return false;
        }
        // The type check and the branch must be in the same block: this is the
        // only case where the branch using the type check can be found cheaply (it
        // ends the block). This function is called twice: when visiting the type
        // check, to decide whether to skip it, and when visiting the branch, to
        // decide whether to lower the type check into it. Without this condition,
        // a type check in a previous block would be emitted twice: in value form
        // when visited (a dead copy, left for dead-code elimination to remove),
        // and again in the branch.
        let block = GraphVisitorStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer::current_input_block(&raw mut (*Self::asm(this)).base_reducer_stack);
        if !Block::contains(block, ig_index) {
            return false;
        }
        let branch = Operation::try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(Block::last_operation(
            block,
            AssemblerWasmLoweringReducerMachineOptimizationReducer::input_graph(Self::asm(this)),
        ));
        !branch.is_null() && BranchOp::condition(branch).base.eq(ig_index)
    }

    #[inline]
    pub unsafe fn lower_global_set_or_get(
        this: *mut Self,
        instance: V<WasmTrustedInstanceData>,
        value: V<Any>,
        global: *const WasmGlobal,
        mode: WasmLoweringReducerGlobalMode,
    ) -> OpIndex {
        let is_mutable = (*global).mutability;
        if is_mutable && (*global).imported {
            let buffers = V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET as i32,
            ));
            let offsets = V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET as i32,
            ));
            let buffer = VByteArray::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                buffers.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::any_tagged(),
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                    (*global).mutable_imported_global_index as i32,
                ),
            ));
            let offset_from_tagged_buffer = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::change_uint32_to_uint_ptr(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                >::load_optional_op_index(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    offsets.base,
                    OptionalOpIndex::from_op_index(OpIndex::invalid()),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::uint32(),
                    FixedIntegerArrayBase::<u32, ByteArray>::offset_of_element_at(
                        (*global).mutable_imported_global_index as i32,
                    ),
                    0,
                )),
            );
            // Note: We need to use `{Load,Store}Op::Kind::tagged_base()` below for
            // correct typing, but that automatically subtracts `HEAP_OBJECT_TAG` so we
            // explicitly add it back as immediate offset.
            // This results in a more compact memory operand (no immediate).
            if matches!(mode, WasmLoweringReducerGlobalMode::Load) {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, buffer.base, OptionalOpIndex::from_op_index(offset_from_tagged_buffer.base), LoadOpKind::tagged_base(), Self::representation_for(this, (*global).type_, true), HEAP_OBJECT_TAG, 0);
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::store_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, buffer.base, OptionalOpIndex::from_op_index(offset_from_tagged_buffer.base), value.base, LoadOpKind::tagged_base(), Self::representation_for(this, (*global).type_, true), if (*global).type_.base.is_ref() { WriteBarrierKind::FullWriteBarrier } else { WriteBarrierKind::NoWriteBarrier }, HEAP_OBJECT_TAG, 0, false, TRUSTED_POINTER_NULL_TAG);
            }
            OpIndex::invalid()
        } else if (*global).type_.base.is_ref() {
            let buffer = V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::TAGGED_GLOBALS_BUFFER_OFFSET as i32,
            ));
            let offset =
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(*(*global).index_in_buffer() as i32);
            if matches!(mode, WasmLoweringReducerGlobalMode::Load) {
                let mut load_kind = LoadOpKind::tagged_base();
                if !is_mutable {
                    load_kind = load_kind.immutable();
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    buffer.base,
                    load_kind,
                    MemoryRepresentation::any_tagged(),
                    offset,
                )
            } else {
                // TODO(jkummerow): Set {WriteBarrierKind::PointerWriteBarrier} when
                // we know that {value} cannot be a Smi.
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::store(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    buffer.base,
                    value.base,
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    WriteBarrierKind::FullWriteBarrier,
                    offset,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
                OpIndex::invalid()
            }
        } else {
            let buffer = V::<ByteArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
            >::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::UNTAGGED_GLOBALS_BUFFER_OFFSET as i32,
            ));
            let offset = <PrimitiveArrayBase<ByteArray, u8>>::offset_of_element_at(*(*global).index_in_buffer() as i32);
            if matches!(mode, WasmLoweringReducerGlobalMode::Load) {
                let mut load_kind = LoadOpKind::tagged_base();
                if !is_mutable {
                    load_kind = load_kind.immutable();
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    buffer.base,
                    load_kind,
                    Self::representation_for(this, (*global).type_, true),
                    offset,
                )
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::store(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    buffer.base,
                    value.base,
                    LoadOpKind::tagged_base(),
                    Self::representation_for(this, (*global).type_, true),
                    WriteBarrierKind::NoWriteBarrier,
                    offset,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
                OpIndex::invalid()
            }
        }
    }
}

impl WasmLoweringReducer<StringEscapeAnalysisReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer
    }

    #[inline]
    pub unsafe fn reduce_global_get(
        this: *mut Self,
        instance: V<WasmTrustedInstanceData>,
        global: *const WasmGlobal,
    ) -> V<Any> {
        V::<Any>::from_op_index(Self::lower_global_set_or_get(
            this,
            instance,
            V::<Any>::from_op_index(OpIndex::invalid()),
            global,
            WasmLoweringReducerGlobalMode::Load,
        ))
    }

    #[inline]
    pub unsafe fn reduce_global_set(
        this: *mut Self,
        instance: V<WasmTrustedInstanceData>,
        value: V<Any>,
        global: *const WasmGlobal,
    ) -> OpIndex {
        Self::lower_global_set_or_get(this, instance, value, global, WasmLoweringReducerGlobalMode::Store)
    }

    #[inline]
    pub unsafe fn reduce_root_constant(this: *mut Self, index: RootIndex) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_root_register(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>), LoadOpKind::raw_aligned().immutable(), MemoryRepresentation::any_uncompressed_tagged(), IsolateData::root_slot_offset(index))
    }

    #[inline]
    pub unsafe fn reduce_is_root_constant(this: *mut Self, object: OpIndex, index: RootIndex) -> V<WordWithBits<32>> {
        if RootsTable::is_read_only(index) {
            let root = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::bitcast_word_ptr_to_tagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::uint_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, crate::static_roots::AddressOf(index) as usize)));
            return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::tagged_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<UnionHeapObject>::from_op_index(object), V::<UnionHeapObject>::from_v_object(root));
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::tagged_equal(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            V::<UnionHeapObject>::from_op_index(object),
            V::<UnionHeapObject>::from_v_heap_object(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::root_constant_with_index(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                index,
            )),
        )
    }

    #[inline]
    pub unsafe fn reduce_null(this: *mut Self, type_: ValueType) -> OpIndex {
        let index: RootIndex = if type_.base.use_wasm_null() { RootIndex::WasmNull } else { RootIndex::NullValue };
        Self::reduce_root_constant(this, index)
    }

    #[inline]
    pub unsafe fn reduce_is_null(this: *mut Self, object: OpIndex, type_: ValueType) -> V<WordWithBits<32>> {
        let index: RootIndex = if type_.base.use_wasm_null() { RootIndex::WasmNull } else { RootIndex::NullValue };
        Self::reduce_is_root_constant(this, object, index)
    }

    #[inline]
    pub unsafe fn reduce_assert_not_null(
        this: *mut Self,
        object: V<Object>,
        frame_state: OptionalV<EagerFrameState>,
        type_: ValueType,
        trap_id: TrapId,
    ) -> V<Object> {
        if trap_id == trap_id::TRAP_NULL_DEREFERENCE {
            if (*V8_FLAGS.p()).wasm_skip_null_checks.to_bool() {
                return object;
            }
            // Use an explicit null check if
            // (1) we cannot use trap handler or
            // (2) the object might be a Smi (anyref, externref, exnref) or
            // (3) null checks for the object's type must check for JS null.
            let use_explicit_check = matches!((*this).null_check_strategy, NullCheckStrategy::Explicit)
                || type_.base.can_be_i31()
                || is_subtype_of_value_type(
                    WASM_EXN_REF.as_non_null().base.to_value_type(),
                    type_.as_non_shared(),
                    (*this).module,
                )
                || !type_.base.use_wasm_null();
            if !use_explicit_check {
                let mut load_kind = LoadOpKind::trap_on_null();
                if *StrongAlias::<SharedFlagTag, bool>::to_bool(&type_.base.is_shared()) {
                    load_kind = load_kind.shared_base();
                }
                if !(*V8_FLAGS.p()).wasm_stringref.to_bool()
                    || !is_subtype_of_value_type(
                        WASM_STRING_REF.as_non_null().base.to_value_type(),
                        type_.as_non_shared(),
                        (*this).module,
                    )
                {
                    load_kind = load_kind.immutable();
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    object.base,
                    load_kind,
                    MemoryRepresentation::tagged_pointer(),
                    offset_of!(HeapObject, map) as i32,
                );
                return object;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, type_)), frame_state, trap_id);
        object
    }

    #[inline]
    pub unsafe fn reduce_rtt_canon(this: *mut Self, rtts: V<FixedArray>, type_index: ModuleTypeIndex) -> V<Map> {
        let map_offset = FixedArray::offset_of_data_start_fixed_array()
            .wrapping_add((type_index.base.index as i32).wrapping_mul(TAGGED_SIZE));
        V::from_op_index(
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                rtts.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::any_tagged(),
                map_offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<WordWithBits<32>> {
        if rtt.base.has_value() {
            Self::reduce_wasm_type_check_rtt(this, object, rtt, config)
        } else {
            Self::reduce_wasm_type_check_abstract(this, object, config)
        }
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_check(
        this: *mut Self,
        ig_index: V<WordWithBits<32>>,
        check: *const WasmTypeCheckOp,
    ) -> V<WordWithBits<32>> {
        if Self::should_lower_into_branch(this, ig_index.base, check) {
            return V::invalid();
        }
        V::from_op_index(
            UniformReducerAdapter::<ValueNumberingReducerWasmLoweringReducer>::reduce_input_graph_wasm_type_check(
                this as *mut UniformReducerAdapter<ValueNumberingReducerWasmLoweringReducer>,
                ig_index.base,
                check,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        let check =
            Operation::try_cast::<WasmTypeCheckOp, { OperationT::<WasmTypeCheckOp>::OPCODE as u8 }>(Graph::get(
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::input_graph(Self::asm(this)),
                BranchOp::condition(branch).base,
            ));
        if check.is_null() || !Self::should_lower_into_branch(this, BranchOp::condition(branch).base, check) {
            return V::from_op_index(
                UniformReducerAdapter::<ValueNumberingReducerWasmLoweringReducer>::reduce_input_graph_branch(
                    this as *mut UniformReducerAdapter<ValueNumberingReducerWasmLoweringReducer>,
                    ig_index.base,
                    branch,
                ),
            );
        }
        // The type check was skipped when visiting it.
        Self::branch_on_wasm_type_check_rtt(
            this,
            GraphVisitor::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::map_to_new_graph_v_object(
                &raw mut (*Self::asm(this)).base_reducer_stack,
                WasmTypeCheckOp::object(check),
                -1,
            ),
            GraphVisitor::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::map_to_new_graph_v_map(
                &raw mut (*Self::asm(this)).base_reducer_stack,
                WasmTypeCheckOp::rtt(check).value(),
                -1,
            ),
            (*check).config,
            GraphVisitor::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::map_to_new_graph(
                &raw const (*Self::asm(this)).base_reducer_stack,
                (*branch).if_true,
            ),
            GraphVisitor::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::map_to_new_graph(
                &raw const (*Self::asm(this)).base_reducer_stack,
                (*branch).if_false,
            ),
            (*branch).hint,
        );
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        if rtt.base.has_value() {
            Self::reduce_wasm_type_cast_rtt(this, object, rtt, frame_state, config)
        } else {
            Self::reduce_wasm_type_cast_abstract(this, object, frame_state, config)
        }
    }

    #[inline]
    pub unsafe fn reduce_any_convert_extern(
        this: *mut Self,
        object: V<Object>,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        is_nullable: bool,
    ) -> V<Object> {
        rt::object!(
            end_label = Label::<Object>::construct_assembler_4(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            null_label = Label_2::construct_assembler_3(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            smi_label = Label_2::construct_assembler_3(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            int_to_smi_label = Label_2::construct_assembler_3(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            heap_number_label = Label_2::construct_assembler_3(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            custom_map_wrapper_label = Label_2::construct_assembler_3(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if is_nullable {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, WASM_EXTERN_REF.base.to_value_type()), BranchHint::None), null_label, rt::zeroed!(tuple_5));
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object), BranchHint::None), smi_label, rt::zeroed!(tuple_5));
        // We don't need to mark the object as potentially-shared because we put
        // TSan annotations on the any->extern conversion.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, instance_types::HEAP_NUMBER_TYPE, StrongAlias::<SharedFlagTag, bool>::from_move(false)), BranchHint::None), heap_number_label, rt::zeroed!(tuple_5));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE, StrongAlias::<SharedFlagTag, bool>::from_move(false)), BranchHint::None), custom_map_wrapper_label, rt::zeroed!(tuple_5));
        // For anything else, just pass through the value.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, end_label, &tuple::<V<Object>>::from_u_2(object));
        if is_nullable {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, null_label, SourceLocation::current_if_debug()).parts();
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, end_label, &tuple::<V<Object>>::from_u::<V<HeapObject>, HeapObject>(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, WASM_ANY_REF.base.to_value_type())));
        }
        // Canonicalize SMI.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, smi_label, SourceLocation::current_if_debug()).parts();
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, end_label, &tuple::<V<Object>>::from_u_2(object));
        // Convert HeapNumber to SMI if possible.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, heap_number_label, SourceLocation::current_if_debug()).parts();
        let float_value = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_heap_number_value(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<HeapNumber>::cast::<Object>(object));
        // Check range of float value.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVFloat64::from_v(float_value), ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float64_constant_f64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, INT31_MIN_VALUE as f64))), BranchHint::None), end_label, &tuple::<V<Object>>::from_u_2(object));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float64_constant_f64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, INT31_MAX_VALUE as f64)), ConstOrVFloat64::from_v(float_value)), BranchHint::None), end_label, &tuple::<V<Object>>::from_u_2(object));
        // Check if value is -0.
        let float_bits = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::bitcast_float64_to_word64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVFloat64::from_v(float_value));
        let is_minus_zero = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::word64_equal(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            ConstOrVWord64::from_v(float_bits),
            ConstOrVWord64::new(MINUS_ZERO_BITS as usize),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(is_minus_zero, BranchHint::None), end_label, &tuple::<V<Object>>::from_u_2(object));
        // Check if value is integral.
        let int_value = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::truncate_float64_to_int32_overflow_undefined_2(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVFloat64::from_v(float_value));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float64_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVFloat64::from_v(float_value), ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::change_int32_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(int_value)))), BranchHint::None), int_to_smi_label, rt::zeroed!(tuple_5));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, end_label, &tuple::<V<Object>>::from_u_2(object));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, int_to_smi_label, SourceLocation::current_if_debug()).parts();
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, end_label, &tuple::<V<Object>>::from_u::<V<Smi>, Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::tag_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(int_value))));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, custom_map_wrapper_label, SourceLocation::current_if_debug()).parts();
        let custom_map = V::<WasmCustomMap>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::load(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            object.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmCustomMapWrapper, wrapped) as i32,
        ));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, end_label, &tuple::<V<Object>>::from_u::<V<WasmCustomMap>, WasmCustomMap>(custom_map));
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label<Object>, TupleObjectV, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, end_label, SourceLocation::current_if_debug()).parts().1;
        result
    }

    #[inline]
    pub unsafe fn reduce_extern_convert_any(this: *mut Self, object: V<Object>, is_nullable: bool) -> V<Object> {
        rt::object!(
            end = Label::<Object>::construct_assembler_4(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if is_nullable {
            {
                let mut state = rt::room!(
                    ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>
                );
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_end_if_wasm_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut state);
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >::control_flow_helper_bind_if(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                                >,
                            ConditionWithHint::new(
                                AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                                >::is_null(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                                        >,
                                    object,
                                    WASM_ANY_REF.base.to_value_type(),
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, end, &tuple::<V<Object>>::from_u::<V<HeapObject>, HeapObject>(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, WASM_EXTERN_REF.base.to_value_type())));
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_finish_if_block_wasm_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
        // TODO(jkummerow): Would be nice if we had type information to decide
        // which checks are necessary.
        // Perhaps move this lowering to the WasmGCTypedOptimizationReducer?
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object), BranchHint::None), end, &tuple::<V<Object>>::from_u_2(object));
        let maybe_shared = StrongAlias::<SharedFlagTag, bool>::from_move((*V8_FLAGS.p()).wasm_shared.to_bool());
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if_not::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, instance_types::WASM_CUSTOM_MAP_TYPE, maybe_shared), BranchHint::None), end, &tuple::<V<Object>>::from_u_2(object));
        // For WasmCustomMaps, fetch or allocate their JS wrapper.
        let maybe_wrapper = V::<Object>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::load(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            object.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmCustomMap, js_wrapper) as i32,
        ));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if_not::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, maybe_wrapper, WASM_EXTERN_REF.base.to_value_type()), BranchHint::False), end, &tuple::<V<Object>>::from_u_2(maybe_wrapper));
        let wrapper: V<JSObject> = if matches!(
            PipelineData::pipeline_kind(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::data(Self::asm(this))),
            TurboshaftPipelineKind::Wasm
        ) {
            V::<JSObject>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::wasm_call_runtime(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::phase_zone(Self::asm(this)), FunctionId::WasmExternConvertAny, initializer_list::<OpIndex> { __begin: &[object.base] as *const [OpIndex; 1] as *const OpIndex, __size: 1 }, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::no_context_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>), StrongAlias::<CanThrowTag, bool>::from_move(true)))
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::call_runtime_wasm_extern_convert_any(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::no_context_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>), &WasmExternConvertAnyArguments { object })
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, end, &tuple::<V<Object>>::from_u::<V<JSObject>, JSObject>(wrapper));
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label<Object>, TupleObjectV, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, end, SourceLocation::current_if_debug()).parts().1;
        result
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_annotation(this: *mut Self, value: V<Object>, type_: ValueType) -> V<Object> {
        // Remove type annotation operations as they are not needed any more.
        value
    }

    #[inline]
    pub unsafe fn reduce_struct_get(
        this: *mut Self,
        object: V<UnionWasmCustomMap>,
        frame_state: OptionalV<EagerFrameState>,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        is_signed: bool,
        null_check: CheckForNull,
        memory_order: optional<u8>,
    ) -> V<Any> {
        let pair { first: explicit_null_check, second: implicit_null_check } =
            Self::null_checks_for_struct_op(this, null_check, field_index);
        if explicit_null_check {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<Object>::from_v_wasm_struct_union(object), WASM_ANY_REF.base.to_value_type())), frame_state, trap_id::TRAP_NULL_DEREFERENCE);
        }
        let mut load_kind: LoadOpKind =
            if implicit_null_check { LoadOpKind::trap_on_null() } else { LoadOpKind::tagged_base() };
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&StructTypeBase::is_shared(type_ as *const StructTypeBase)) {
            load_kind = load_kind.shared_base();
        }
        if field_index == StructGetOp::DESC_FIELD_INDEX {
            // Can't use {load_map_field} because that doesn't support specifying
            // {LoadOp::Kind::trap_on_null}.
            let map = V::<Map>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                object.base,
                load_kind.immutable(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(HeapObject, map) as i32,
            ));
            if *StrongAlias::<SharedFlagTag, bool>::to_bool(&StructTypeBase::is_shared(type_ as *const StructTypeBase))
            {
                unimplemented!();
            }
            if (*V8_FLAGS.p()).wasm_merged_descriptors.to_bool() {
                return V::from_v_map(map);
            }
            return V::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                map.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(Map, instance_descriptors) as i32,
            ));
        }
        if !StructTypeBase::mutability(type_ as *const StructTypeBase, field_index as u32) {
            load_kind = load_kind.immutable();
        }
        if memory_order.base.base.base.base.base.has_value() {
            // TODO(mliedtke): Support acquire release semantics if specified as the
            // memory order.
            load_kind = load_kind.atomic();
        }
        let repr = Self::representation_for(this, StructType::field(type_, field_index as u32), is_signed);
        V::from_op_index(
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                object.base,
                load_kind,
                repr,
                WasmStruct::field_offset(type_, field_index),
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_struct_set(
        this: *mut Self,
        object: V<UnionWasmCustomMap>,
        value: V<Any>,
        frame_state: OptionalV<EagerFrameState>,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        mut memory_order: optional<u8>,
        write_barrier: WriteBarrierKind,
        kind: StructSetOpKind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if eq_x_v(&raw const memory_order, &atomic_memory_order::ACQ_REL) {
            memory_order = optional::<u8>::from_v(atomic_memory_order::SEQ_CST);
        }
        let pair { first: explicit_null_check, second: implicit_null_check } =
            Self::null_checks_for_struct_op(this, null_check, field_index);
        if explicit_null_check {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<Object>::from_v_wasm_struct_union(object), WASM_ANY_REF.base.to_value_type())), frame_state, trap_id::TRAP_NULL_DEREFERENCE);
        }
        let mut store_kind: LoadOpKind =
            if implicit_null_check { LoadOpKind::trap_on_null() } else { LoadOpKind::tagged_base() };
        if memory_order.base.base.base.base.base.has_value() {
            store_kind = store_kind.atomic();
        }
        let repr = Self::representation_for(this, StructType::field(type_, field_index as u32), true);
        // TODO(jkummerow): Be smarter when selecting the WriteBarrierKind:
        //  - if {value} is always an i31: NoWriteBarrier
        //  - if {value} is never an i31: PointerWriteBarrier
        // And apply the same logic to array_set.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::store_atomic_memory_order(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object.base, value.base, store_kind, repr, write_barrier, memory_order, WasmStruct::field_offset(type_, field_index), 0, matches!(kind, StructSetOpKind::Initialize), TRUSTED_POINTER_NULL_TAG);
        V::from_op_index(OpIndex::invalid())
    }

    #[inline]
    pub unsafe fn reduce_struct_atomic_rmw(
        this: *mut Self,
        object: V<UnionWasmCustomMap>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOpBinOp,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        memory_order: AtomicMemoryOrder,
    ) -> V<UntaggedUnionWord32> {
        let pair { first: explicit_null_check, second: implicit_null_check } =
            Self::null_checks_for_struct_op(this, null_check, field_index);
        if explicit_null_check {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::is_null(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    V::<Object>::from_v_wasm_struct_union(object),
                    WASM_ANY_REF.base.to_value_type(),
                )),
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let repr = Self::representation_for(this, StructType::field(type_, field_index as u32), false);
        let offset = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, WasmStruct::field_offset(type_, field_index).wrapping_sub(HEAP_OBJECT_TAG) as usize);
        let kind: MemoryAccessKind =
            if implicit_null_check { MemoryAccessKind::Trapping } else { MemoryAccessKind::Normal };
        if matches!(bin_op, AtomicRMWOpBinOp::CompareExchange) {
            V::<UntaggedUnionWord32>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::atomic_compare_exchange(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                V::<Any>::from_v_wasm_struct_union(object),
                offset,
                expected.value(),
                value,
                repr.to_register_representation(),
                repr,
                kind,
                RegisterRepresentation::tagged(),
            ))
        } else {
            V::<UntaggedUnionWord32>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::atomic_rmw(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                V::<Any>::from_v_wasm_struct_union(object),
                offset,
                value,
                bin_op,
                repr.to_register_representation(),
                repr,
                kind,
                RegisterRepresentation::tagged(),
            ))
        }
    }

    #[inline]
    pub unsafe fn array_index_to_int_ptr(this: *mut Self, index: V<WordWithBits<32>>) -> V<WordWithBits<64>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::change_uint32_to_uint_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, index)
    }

    #[inline]
    pub unsafe fn reduce_array_get(
        this: *mut Self,
        array: VWasmArray,
        index: V<WordWithBits<32>>,
        array_type: *const ArrayType,
        is_signed: bool,
        memory_order: optional<u8>,
        shared_base: StrongAlias<SharedFlagTag, bool>,
    ) -> V<Any> {
        let is_mutable = (*array_type).base.mutability();
        let mut load_kind = LoadOpKind::tagged_base();
        if !is_mutable {
            load_kind = load_kind.immutable();
        }
        if memory_order.base.base.base.base.base.has_value() {
            load_kind = load_kind.atomic();
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const shared_base) {
            load_kind = load_kind.shared_base();
        }
        V::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, array.base, OptionalOpIndex::from_op_index(Self::array_index_to_int_ptr(this, index).base), load_kind, Self::representation_for(this, (*array_type).element_type(), is_signed), WasmArray::header_size_with_is_shared((*array_type).base.is_shared()), (*array_type).element_type().base.value_kind_size_log2()))
    }

    #[inline]
    pub unsafe fn reduce_array_set(
        this: *mut Self,
        array: VWasmArray,
        index: V<WordWithBits<32>>,
        value: V<Any>,
        element_type: ValueType,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        mut memory_order: optional<u8>,
        write_barrier: WriteBarrierKind,
        kind: ArraySetOpKind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if eq_x_v(&raw const memory_order, &atomic_memory_order::ACQ_REL) {
            memory_order = optional::<u8>::from_v(atomic_memory_order::SEQ_CST);
        }
        let mut store_kind = LoadOpKind::tagged_base();
        if memory_order.base.base.base.base.base.has_value() {
            store_kind = store_kind.atomic();
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::store_optional_op_index_atomic_memory_order(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, array.base, OptionalOpIndex::from_op_index(Self::array_index_to_int_ptr(this, index).base), value.base, store_kind, Self::representation_for(this, element_type, true), write_barrier, memory_order, WasmArray::header_size_with_is_shared(is_shared), element_type.base.value_kind_size_log2(), matches!(kind, ArraySetOpKind::Initialize), TRUSTED_POINTER_NULL_TAG);
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_array_atomic_rmw(
        this: *mut Self,
        array: VWasmArray,
        index: V<WordWithBits<32>>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOpBinOp,
        element_type: ValueType,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        memory_order: AtomicMemoryOrder,
    ) -> OpIndex {
        let repr = Self::representation_for(this, element_type, false);
        let index_scaled = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::word_ptr_shift_left(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            ConstOrVWord64::from_v(Self::array_index_to_int_ptr(this, index)),
            ConstOrVWord32::new(element_type.base.value_kind_size_log2() as u32),
        );
        let offset = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word_ptr_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord64::from_v(index_scaled), ConstOrVWord64::new(WasmArray::header_size_with_is_shared(is_shared).wrapping_sub(HEAP_OBJECT_TAG) as usize));
        if matches!(bin_op, AtomicRMWOpBinOp::CompareExchange) {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::atomic_compare_exchange(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<Any>::from_v_wasm_array_union(array), offset, expected.value(), value, repr.to_register_representation(), repr, MemoryAccessKind::Normal, RegisterRepresentation::tagged())
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::atomic_rmw(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                V::<Any>::from_v_wasm_array_union(array),
                offset,
                value,
                bin_op,
                repr.to_register_representation(),
                repr,
                MemoryAccessKind::Normal,
                RegisterRepresentation::tagged(),
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_array_length(
        this: *mut Self,
        array: VWasmArray,
        frame_state: OptionalV<EagerFrameState>,
        null_check: CheckForNull,
        shared_base: StrongAlias<SharedFlagTag, bool>,
    ) -> V<WordWithBits<32>> {
        let explicit_null_check = matches!(null_check, CheckForNull::WithNullCheck)
            && matches!((*this).null_check_strategy, NullCheckStrategy::Explicit);
        let implicit_null_check = matches!(null_check, CheckForNull::WithNullCheck)
            && matches!((*this).null_check_strategy, NullCheckStrategy::TrapHandler);
        if explicit_null_check {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<Object>::from_v_wasm_array_union(array), WASM_ANY_REF.base.to_value_type())), frame_state, trap_id::TRAP_NULL_DEREFERENCE);
        }
        let mut load_kind: LoadOpKind = if implicit_null_check {
            LoadOpKind::trap_on_null().immutable()
        } else {
            LoadOpKind::tagged_base().immutable()
        };
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const shared_base) {
            load_kind = load_kind.shared_base();
        }
        V::from_op_index(
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                array.base,
                load_kind,
                Self::representation_for(this, WASM_I32.to_value_type(), true),
                offset_of!(WasmArray, length) as i32,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_array(
        this: *mut Self,
        rtt: V<Map>,
        length: V<WordWithBits<32>>,
        array_type: *const ArrayType,
    ) -> V<WasmArray> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_not(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            ConstOrVWord32::from_v(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::uint32_less_than_or_equal(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                ConstOrVWord32::from_v(length),
                ConstOrVWord32::new(WasmArray::max_length(array_type) as u32),
            )),
            trap_id::TRAP_ARRAY_TOO_LARGE,
        );
        let element_type = (*array_type).element_type();
        let is_shared = (*array_type).base.is_shared();
        // round_up(length * value_size, OBJECT_ALIGNMENT) =
        //   RoundDown(length * value_size + OBJECT_ALIGNMENT - 1,
        //             OBJECT_ALIGNMENT);
        let padded_length = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::word32_bitwise_and(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            ConstOrVWord32::from_v(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::word32_add(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::word32_mul(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    ConstOrVWord32::from_v(length),
                    ConstOrVWord32::new(element_type.base.value_kind_size() as u32),
                )),
                ConstOrVWord32::new((OBJECT_ALIGNMENT - 1) as u32),
            )),
            ConstOrVWord32::new(-OBJECT_ALIGNMENT as u32),
        );
        let mut a = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::allocate::<WasmArray>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::change_uint32_to_uint_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(padded_length), ConstOrVWord32::new(WasmArray::header_size_with_is_shared(is_shared) as u32)))), if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared) { AllocationType::SharedOld } else { AllocationType::Young }, if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared) { AllocationAlignment::DoubleAligned } else { AllocationAlignment::TaggedAligned });
        // TODO(14108): The map and empty fixed array initialization should be an
        // immutable store.
        // not used for stores
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::initialize_field_field_access::<WasmArray>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut a, &AccessBuilder::for_map(if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared) { WriteBarrierKind::MapWriteBarrier } else { WriteBarrierKind::NoWriteBarrier }, is_shared), V::<Any>::from_v_map(rtt));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::initialize_field_field_access::<WasmArray>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut a, &AccessBuilder::for_js_object_properties_or_hash(), V::<Any>::from_v_heap_object(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::root_constant_with_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, RootIndex::EmptyFixedArray)));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::initialize_field_field_access::<WasmArray>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut a, &AccessBuilder::for_wasm_array_length(), V::<Any>::from_v_word32_word_with_bits(length));
        // Note: Only the array header initialization is finished here, the elements
        // still need to be initialized by other code.
        let array = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::finish_initialization::<WasmArray>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut a);
        array
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_struct(
        this: *mut Self,
        rtt: V<Map>,
        struct_type: *const StructType,
        type_index: ModuleTypeIndex,
    ) -> V<WasmStruct> {
        // Only the WasmAllocateDescriptorStruct builtin can allocate descriptors.
        let size = WasmStruct::size(struct_type);
        let mut s =
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::allocate::<
                WasmStruct,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                ConstOrVWord64::new(size as usize),
                if *StrongAlias::<SharedFlagTag, bool>::to_bool(&StructTypeBase::is_shared(
                    struct_type as *const StructTypeBase,
                )) {
                    AllocationType::SharedOld
                } else {
                    AllocationType::Young
                },
                if *StrongAlias::<SharedFlagTag, bool>::to_bool(&StructTypeBase::is_shared(
                    struct_type as *const StructTypeBase,
                )) {
                    AllocationAlignment::DoubleAligned
                } else {
                    AllocationAlignment::TaggedAligned
                },
            );
        // Objects allocated into old-space need a write barrier for initialization.
        // not used for stores
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::initialize_field_field_access::<WasmStruct>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut s, &AccessBuilder::for_map(if *StrongAlias::<SharedFlagTag, bool>::to_bool(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) { WriteBarrierKind::MapWriteBarrier } else { WriteBarrierKind::NoWriteBarrier }, StructTypeBase::is_shared(struct_type as *const StructTypeBase)), V::<Any>::from_v_map(rtt));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::initialize_field_field_access::<WasmStruct>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut s, &AccessBuilder::for_js_object_properties_or_hash(), V::<Any>::from_v_heap_object(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::root_constant_with_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, RootIndex::EmptyFixedArray)));
        // Note: Struct initialization isn't finished here, the user defined fields
        // still need to be initialized by other operations.
        let struct_value = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::finish_initialization::<WasmStruct>(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            &raw mut s,
        );
        struct_value
    }

    #[inline]
    pub unsafe fn reduce_wasm_ref_func(
        this: *mut Self,
        wasm_instance: V<WasmTrustedInstanceData>,
        function_index: u32,
    ) -> V<WasmFuncRef> {
        let func_refs = V::<FixedArray>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::load(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            wasm_instance.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::tagged_pointer(),
            WasmTrustedInstanceData::FUNC_REFS_OFFSET as i32,
        ));
        let maybe_func_ref = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::load_fixed_array_element(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            func_refs,
            function_index as i32,
        );
        rt::object!(
            done = Label::<WasmFuncRef>::construct_assembler_4(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_end_if_wasm_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut state);
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >::control_flow_helper_bind_if(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                            >,
                        ConditionWithHint::new(
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                            >::is_smi(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                                    >,
                                maybe_func_ref,
                            ),
                            BranchHint::False,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let from_builtin = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >::call_wasm_builtin::<*const WasmRefFuncArguments, WasmFuncRef, WasmRefFunc>(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                            >,
                        &WasmRefFuncArguments {
                            wasm_instance,
                            function_index: AssemblerOpInterface::<
                                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                            >::word32_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                                    >,
                                function_index,
                            ),
                        },
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<WasmFuncRef>, *const tuple<V<WasmFuncRef>>, tuple<V<WasmFuncRef>>, tuple<V<WasmFuncRef>>, LabelBase<false, WasmFuncRef>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, &tuple::<V<WasmFuncRef>>::from_u_2(from_builtin));
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >::control_flow_helper_bind_else(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                            >,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<WasmFuncRef>, *const tuple<V<WasmFuncRef>>, tuple<V<WasmFuncRef>>, tuple<V<WasmFuncRef>>, LabelBase<false, WasmFuncRef>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, &tuple::<V<WasmFuncRef>>::from_u_2(V::<WasmFuncRef>::cast::<Object>(maybe_func_ref)));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_finish_if_block_wasm_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let result_value = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::control_flow_helper_bind::<
            Label<WasmFuncRef>,
            TupleWasmFuncRefV,
            LabelBase<false, WasmFuncRef>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        result_value
    }

    #[inline]
    pub unsafe fn reduce_string_as_wtf16(this: *mut Self, string: V<String>) -> V<String> {
        rt::object!(
            done = Label::<String>::construct_assembler_4(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_instance_type_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<Object>::from_v_string(string), StrongAlias::<SharedFlagTag, bool>::from_move(false)));
        let string_representation = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::word32_bitwise_and(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            ConstOrVWord32::from_v(instance_type),
            ConstOrVWord32::new(STRING_REPRESENTATION_MASK),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label<String>, *const tuple<V<String>>, tuple<V<String>>, tuple<V<String>>, LabelBase<false, String>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(string_representation), ConstOrVWord32::new(kSeqStringTag)), BranchHint::None), done, &tuple::<V<String>>::from_u_2(string));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<String>, *const tuple<V<String>>, tuple<V<String>>, tuple<V<String>>, LabelBase<false, String>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, &tuple::<V<String>>::from_u_2(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::wasm_call_builtin_through_jumptable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &tuple::<V<String>>::from_u_2(string))));
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label<String>, TupleStringV, LabelBase<false, String>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, SourceLocation::current_if_debug()).parts().1;
        result
    }

    #[inline]
    pub unsafe fn reduce_string_prepare_for_get_code_unit(this: *mut Self, original_string: V<Object>) -> OpIndex {
        // string
        // instance type
        // offset
        rt::object!(dispatch = LoopLabelObject::construct_2(Self::asm(this), SourceLocation::current_if_debug()));
        // string
        // instance type
        // offset
        rt::object!(
            direct_string = LabelObject::<WordWithBits<32>>::construct_2(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // These values will be used to replace the original node's projections.
        // The first, "string", is either a SeqString or Tagged<Smi>(0) (in case of
        // external string). Notably this makes it GC-safe: if that string moves,
        // this pointer will be updated accordingly. The second, "offset", has full
        // register width so that it can be used to store external pointers: for
        // external strings, we add up the character backing store's base address
        // and any slice offset. The third, "character width", is a shift width,
        // i.e. it is 0 for one-byte strings, 1 for two-byte strings,
        // CHAR_WIDTH_BAILOUT_SENTINEL for uncached external strings (for which
        // "string"/"offset" are invalid and unusable).
        // string
        // offset
        // character width
        rt::object!(
            done = LabelObject::<WordWithBits<64>>::construct_2(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let original_type = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_instance_type_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, original_string, StrongAlias::<SharedFlagTag, bool>::from_move(false)));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_loop_label_ref::<LoopLabelObject, *const TupleWord32ConstOrV, TupleWord32VObject, TupleWord32ConstOrV>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, dispatch, &TupleWord32ConstOrV::with_u_word32(original_string, original_type, 0));
        let (mut run_loop_672, string, instance_type, offset) = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::control_flow_helper_bind_loop::<
            LoopLabelObject,
            TupleObjectVWord32,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            dispatch,
            SourceLocation::current_if_debug(),
        )
        .parts();
        while run_loop_672 {
            {
                rt::object!(
                    thin_string = Label_2::construct_assembler_3(
                        Self::asm(this),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                rt::object!(
                    cons_string = Label_2::construct_assembler_3(
                        Self::asm(this),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<LabelObject<WordWithBits<32>>, *const TupleWord32ConstOrV, TupleWord32VObject, TupleWord32ConstOrV, LabelBaseObjectWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(IS_INDIRECT_STRING_MASK))), ConstOrVWord32::new(IS_DIRECT_STRING_TAG as u32)), BranchHint::None), direct_string, &TupleWord32ConstOrV::with_u_object(string, instance_type, offset));
                // Handle indirect strings.
                let string_representation = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::word32_bitwise_and(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    ConstOrVWord32::from_v(instance_type),
                    ConstOrVWord32::new(STRING_REPRESENTATION_MASK),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(string_representation), ConstOrVWord32::new(kThinStringTag)), BranchHint::None), thin_string, rt::zeroed!(tuple_5));
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(string_representation), ConstOrVWord32::new(kConsStringTag)), BranchHint::None), cons_string, rt::zeroed!(tuple_5));
                // Sliced string.
                let new_offset = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(offset), ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::untag_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_field::<Smi>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, string, &AccessBuilder::for_sliced_string_offset()))));
                let parent = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::load_field::<Object>(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    string,
                    &AccessBuilder::for_sliced_string_parent(),
                );
                let parent_type = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_instance_type_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, parent, StrongAlias::<SharedFlagTag, bool>::from_move(false)));
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_loop_label_ref::<LoopLabelObject, *const TupleWord32ConstOrV, TupleWord32VObject, TupleWord32ConstOrV>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, dispatch, &TupleWord32ConstOrV::with_u_object(parent, parent_type, new_offset));
                // Thin string.
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, thin_string, SourceLocation::current_if_debug()).parts();
                let actual = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::load_field::<Object>(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    string,
                    &AccessBuilder::for_thin_string_actual(),
                );
                let actual_type = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_instance_type_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, actual, StrongAlias::<SharedFlagTag, bool>::from_move(false)));
                // ThinStrings always reference (internalized) direct strings.
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<LabelObject<WordWithBits<32>>, *const TupleWord32ConstOrV, TupleWord32VObject, TupleWord32ConstOrV, LabelBaseObjectWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, direct_string, &TupleWord32ConstOrV::with_u_object(actual, actual_type, offset));
                // Flat cons string. (Non-flat cons strings are ruled out by
                // string.as_wtf16.)
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, cons_string, SourceLocation::current_if_debug()).parts();
                let first = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::load_field::<Object>(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    string,
                    &AccessBuilder::for_cons_string_first(),
                );
                let first_type = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_instance_type_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, first, StrongAlias::<SharedFlagTag, bool>::from_move(false)));
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_loop_label_ref::<LoopLabelObject, *const TupleWord32ConstOrV, TupleWord32VObject, TupleWord32ConstOrV>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, dispatch, &TupleWord32ConstOrV::with_u_object(first, first_type, offset));
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_end_loop::<LoopLabelObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, dispatch);
            run_loop_672 = false;
        }
        {
            let (_, string, instance_type, offset) = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::control_flow_helper_bind::<
                LabelObject<WordWithBits<32>>,
                TupleObjectVWord32,
                LabelBaseObjectWord32NoLoop,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                direct_string,
                SourceLocation::current_if_debug(),
            )
            .parts();
            let is_onebyte = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::word32_bitwise_and(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                ConstOrVWord32::from_v(instance_type),
                ConstOrVWord32::new(STRING_ENCODING_MASK),
            );
            // Char width shift is 1 - (is_onebyte).
            let charwidth_shift = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::word32_sub(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                ConstOrVWord32::new(1),
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::word32_shift_right_logical(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    ConstOrVWord32::from_v(is_onebyte),
                    ConstOrVWord32::new(3),
                )),
            );
            rt::object!(
                external = Label_2::construct_assembler_3(
                    Self::asm(this),
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            let string_representation = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::word32_bitwise_and(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                ConstOrVWord32::from_v(instance_type),
                ConstOrVWord32::new(STRING_REPRESENTATION_MASK),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(string_representation), ConstOrVWord32::new(kExternalStringTag)), BranchHint::None), external, rt::zeroed!(tuple_5));
            // Sequential string.
            let chars_start_offset = AccessBuilder::for_seq_one_byte_string_character().header_size;
            let final_offset = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::word32_add(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                ConstOrVWord32::new(chars_start_offset.wrapping_sub(HEAP_OBJECT_TAG) as u32),
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::word32_shift_left(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    ConstOrVWord32::from_v(offset),
                    ConstOrVWord32::from_v(charwidth_shift),
                )),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<LabelObject<WordWithBits<64>>, *const TupleWord64ConstOrV, TupleWord64VObject, TupleWord64ConstOrV, LabelBaseObjectWord64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, &{
                let a = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::change_int32_to_int_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(final_offset));
                TupleWord64ConstOrV::with_u_object(string, a, charwidth_shift)
            });
            // External string.
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, external, SourceLocation::current_if_debug()).parts();
            // offset
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<LabelObject<WordWithBits<64>>, *const TupleWord64ConstOrV, TupleWord64VObject, TupleWord64ConstOrV, LabelBaseObjectWord64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(UNCACHED_EXTERNAL_STRING_MASK)), BranchHint::None), done, &TupleWord64ConstOrV::with_u_word64_object(string, 0, CHAR_WIDTH_BAILOUT_SENTINEL));
            let field_access = AccessBuilder::for_external_string_resource_data();
            let resource = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::load_external_pointer_from_object(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                string,
                field_access.offset,
                field_access.external_pointer_tag,
            );
            let shifted_offset = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::word32_shift_left(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                ConstOrVWord32::from_v(offset),
                ConstOrVWord32::from_v(charwidth_shift),
            );
            let final_offset_external = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::word_ptr_add(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                ConstOrVWord64::from_v(resource),
                ConstOrVWord64::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::change_int32_to_int_ptr(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    ConstOrVWord32::from_v(shifted_offset),
                )),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<LabelObject<WordWithBits<64>>, *const TupleWord64ConstOrV, TupleWord64VObject, TupleWord64ConstOrV, LabelBaseObjectWord64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, &TupleWord64ConstOrV::with_u_word64_smi(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::smi_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, Smi::from_int(0)), final_offset_external, charwidth_shift));
        }
        let (_, base, final_offset, charwidth_shift) = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::control_flow_helper_bind::<
            LabelObject<WordWithBits<64>>,
            TupleObjectVWord64,
            LabelBaseObjectWord64,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            done,
            SourceLocation::current_if_debug(),
        )
        .parts();
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::make_tuple_initializer_list(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, initializer_list::<V<Any>> { __begin: &[V::<Any>::from_v_object(base), V::<Any>::from_v_word64_word_with_bits(final_offset), V::<Any>::from_v_word32_word_with_bits(charwidth_shift)] as *const [V<Any>; 3] as *const V<Any>, __size: 3 }).base
    }

    #[inline]
    pub unsafe fn object_is_unshared(this: *mut Self, object: V<HeapObject>) -> V<WordWithBits<32>> {
        let flags = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_page_flags(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object);
        let is_shared = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word_ptr_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord64::from_v(flags), ConstOrVWord64::new(MemoryChunkFlag::IN_WRITABLE_SHARED_SPACE as usize));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word_ptr_equal(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            ConstOrVWord64::from_v(is_shared),
            ConstOrVWord64::new(0),
        )
    }

    #[inline]
    pub unsafe fn reject_shared_wasm_objects_if_unshared(
        this: *mut Self,
        object: V<HeapObject>,
        config: WasmTypeCheckConfig,
        result_label: *mut Label<WordWithBits<32>>,
    ) {
        if !(*V8_FLAGS.p()).wasm_shared.to_bool()
            || *StrongAlias::<SharedFlagTag, bool>::to_bool(&config.to.base.is_shared())
            || *StrongAlias::<SharedFlagTag, bool>::to_bool(&config.from.base.is_shared())
            || !config.from.base.is_reference_to(generic_kind::ANY)
        {
            return;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if_not::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(Self::object_is_unshared(this, object), BranchHint::True), result_label, &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, 0)));
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check_abstract(
        this: *mut Self,
        object: V<Object>,
        config: WasmTypeCheckConfig,
    ) -> V<WordWithBits<32>> {
        let object_can_be_i31 = config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::EXTERN);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base = StrongAlias::<SharedFlagTag, bool>::from_move(
            (*V8_FLAGS.p()).wasm_shared.to_bool()
                && *StrongAlias::<SharedFlagTag, bool>::to_bool(&config.from.base.is_shared()),
        );
        let mut result = V::<WordWithBits<32>>::new();
        rt::object!(
            end_label = Label::<WordWithBits<32>>::construct_assembler_4(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let to_kind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check. They need no control flow.
            if is_null_kind(to_kind) {
                result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, config.from);
                break 'once;
            }
            let only_needs_not_smi_check = !config.to.base.can_be_i31()
                && is_heap_subtype_of(config.from.as_non_i31().heap_type(), config.to.heap_type(), (*this).module);
            // Null checks performed by any other type check need control flow. We can
            // skip the null check if success is determined by a Smi check.
            if config.from.base.is_nullable()
                && !WASM_REF_I31.base.eq(config.to)
                && !(only_needs_not_smi_check && config.to.base.is_nullable())
            {
                let result_2: i32 = if config.to.base.is_nullable() { 1 } else { 0 };
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, config.from), BranchHint::False), end_label, &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, result_2)));
            }
            // i31 is special in that the Smi check is the last thing to do.
            if to_kind == generic_kind::I31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                result = if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object)
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, 0)
                };
                break 'once;
            }
            if only_needs_not_smi_check {
                result = if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object)), ConstOrVWord32::new(0))
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, 1)
                };
                break 'once;
            }
            if object_can_be_i31 {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object), BranchHint::False), end_label, &tuple::<ConstOrVWord32>::from_u_i32(if config.to.base.can_be_i31() { 1 } else { 0 }));
            }
            if to_kind == generic_kind::EQ {
                Self::reject_shared_wasm_objects_if_unshared(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    end_label,
                );
                // TODO(jkummerow): Here and elsewhere in this file, use
                // {LoadImmutableMapField} whenever the input is guaranteed to be a
                // Wasm object (i.e. not a string).
                Self::reject_non_wasm_object(this, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<Object>::from_v_heap_object(V::<HeapObject>::cast::<Object>(object)), StrongAlias::<SharedFlagTag, bool>::from_move(false)), end_label);
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, end_label, &tuple::<ConstOrVWord32>::from_u_i32(1));
                break 'once;
            }
            if to_kind == generic_kind::ARRAY {
                Self::reject_shared_wasm_objects_if_unshared(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    end_label,
                );
                result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, instance_types::WASM_ARRAY_TYPE, shared_base);
                break 'once;
            }
            if to_kind == generic_kind::STRUCT {
                Self::reject_shared_wasm_objects_if_unshared(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    end_label,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, instance_types::WASM_STRUCT_TYPE, shared_base), BranchHint::True), end_label, &tuple::<ConstOrVWord32>::from_u_i32(1));
                // Only the first access to an object needs to set the right
                // right {shared_base} as long as that's only used for TSan, but let's
                // be consistent and future-proof.
                result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, instance_types::WASM_CUSTOM_MAP_TYPE, shared_base);
                break 'once;
            }
            if to_kind == generic_kind::STRING || to_kind == generic_kind::EXTERN_STRING {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_instance_type_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, shared_base));
                result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::uint32_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(instance_types::FIRST_NONSTRING_TYPE as u32));
                break 'once;
            }
            unreachable!();
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, end_label, &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(result));
        let final_result = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::control_flow_helper_bind::<Label<WordWithBits<32>>, TupleWord32VBool, LabelBaseWord32NoLoop>(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            end_label,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        final_result
    }

    #[inline]
    pub unsafe fn trap_on_shared_wasm_objects_if_unshared(
        this: *mut Self,
        object: V<HeapObject>,
        config: WasmTypeCheckConfig,
        frame_state: OptionalV<EagerFrameState>,
    ) {
        if !(*V8_FLAGS.p()).wasm_shared.to_bool()
            || *StrongAlias::<SharedFlagTag, bool>::to_bool(&config.to.base.is_shared())
            || *StrongAlias::<SharedFlagTag, bool>::to_bool(&config.from.base.is_shared())
            || !config.from.base.is_reference_to(generic_kind::ANY)
        {
            return;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_not_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(Self::object_is_unshared(this, object)), frame_state, trap_id::TRAP_ILLEGAL_CAST);
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast_abstract(
        this: *mut Self,
        object: V<Object>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        let object_can_be_i31 = config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::EXTERN);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base = StrongAlias::<SharedFlagTag, bool>::from_move(
            (*V8_FLAGS.p()).wasm_shared.to_bool()
                && *StrongAlias::<SharedFlagTag, bool>::to_bool(&config.from.base.is_shared()),
        );
        rt::object!(
            end_label = Label_2::construct_assembler_3(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let to_kind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check.
            if is_null_kind(to_kind) {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_not_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_null(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, config.from)), frame_state, trap_id::TRAP_ILLEGAL_CAST);
                break 'once;
            }
            let only_needs_not_smi_check = !config.to.base.can_be_i31()
                && is_heap_subtype_of(config.from.as_non_i31().heap_type(), config.to.heap_type(), (*this).module);
            // Null checks performed by any other type cast can only be skipped if
            // a Smi check is the only operation we'll need.
            if config.from.base.is_nullable()
                && !WASM_REF_I31.base.eq(config.to)
                && !(only_needs_not_smi_check && config.to.base.is_nullable())
            {
                let is_null = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::is_null(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    object,
                    config.from,
                );
                if config.to.base.is_nullable() {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(is_null, BranchHint::False), end_label, rt::zeroed!(tuple_5));
                } else if !(*V8_FLAGS.p()).wasm_skip_null_checks.to_bool() {
                    // TODO(jkummerow): Consider using a trapping map load instead, and
                    // adjusting its message to be "illegal cast" instead of "null deref".
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(is_null), frame_state, trap_id::TRAP_ILLEGAL_CAST);
                }
            }
            if to_kind == generic_kind::I31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                let success: V<WordWithBits<32>> = if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object)
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, 0)
                };
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_not_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(success), frame_state, trap_id::TRAP_ILLEGAL_CAST);
                break 'once;
            }
            if only_needs_not_smi_check {
                if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object)), frame_state, trap_id::TRAP_ILLEGAL_CAST);
                }
                break 'once;
            }
            if object_can_be_i31 {
                if config.to.base.can_be_i31() {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object), BranchHint::False), end_label, rt::zeroed!(tuple_5));
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object)), frame_state, trap_id::TRAP_ILLEGAL_CAST);
                }
            }
            if to_kind == generic_kind::EQ {
                Self::trap_on_shared_wasm_objects_if_unshared(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    frame_state,
                );
                Self::trap_on_non_wasm_object(this, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<Object>::from_v_heap_object(V::<HeapObject>::cast::<Object>(object)), shared_base), frame_state);
                break 'once;
            }
            if to_kind == generic_kind::ARRAY {
                Self::trap_on_shared_wasm_objects_if_unshared(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    frame_state,
                );
                // Same as above.
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_not_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, instance_types::WASM_ARRAY_TYPE, shared_base)), frame_state, trap_id::TRAP_ILLEGAL_CAST);
                break 'once;
            }
            if to_kind == generic_kind::STRUCT {
                Self::trap_on_shared_wasm_objects_if_unshared(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    frame_state,
                );
                rt::object!(
                    fallthrough = Label_2::construct_assembler_3(
                        Self::asm(this),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, instance_types::WASM_STRUCT_TYPE, shared_base), BranchHint::True), fallthrough, rt::zeroed!(tuple_5));
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_not_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::has_instance_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, instance_types::WASM_CUSTOM_MAP_TYPE, shared_base)), frame_state, trap_id::TRAP_ILLEGAL_CAST);
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, fallthrough, rt::zeroed!(tuple_5));
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, fallthrough, SourceLocation::current_if_debug()).parts();
                break 'once;
            }
            if to_kind == generic_kind::STRING || to_kind == generic_kind::EXTERN_STRING {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_instance_type_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, shared_base));
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_not_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::uint32_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(instance_types::FIRST_NONSTRING_TYPE as u32))), frame_state, trap_id::TRAP_ILLEGAL_CAST);
                break 'once;
            }
            unreachable!();
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, end_label, rt::zeroed!(tuple_5));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, end_label, SourceLocation::current_if_debug()).parts();
        object
    }

    #[inline]
    pub unsafe fn load_immediate_super_rtt(this: *mut Self, map: V<Map>) -> V<Object> {
        V::<Object>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::load(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            map.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(Map, dependent_code) as i32,
        ))
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        rt::object!(
            end_label = Label_2::construct_assembler_3(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // TODO(jkummerow): Consider using a trapping map load instead of the null
        // check, and adjusting its message to be "illegal cast" instead of "null
        // deref".
        Self::emit_wasm_type_check_rtt::<
            WasmLoweringReducerReduceWasmTypeCastRttClosure<StringEscapeAnalysisReducer>,
            WasmLoweringReducerReduceWasmTypeCastRttClosure_2<StringEscapeAnalysisReducer>,
        >(
            this,
            object,
            rtt.value(),
            config,
            (*V8_FLAGS.p()).wasm_skip_null_checks.to_bool(),
            WasmLoweringReducerReduceWasmTypeCastRttClosure::<StringEscapeAnalysisReducer> {
                this_: this,
                frame_state,
                end_label,
            },
            WasmLoweringReducerReduceWasmTypeCastRttClosure_2::<StringEscapeAnalysisReducer> {
                this_: this,
                frame_state,
                end_label,
            },
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, end_label, SourceLocation::current_if_debug()).parts();
        object
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<WordWithBits<32>> {
        rt::object!(
            end_label = Label::<WordWithBits<32>>::construct_assembler_4(
                Self::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        Self::emit_wasm_type_check_rtt::<
            WasmLoweringReducerReduceWasmTypeCheckRttClosure<StringEscapeAnalysisReducer>,
            WasmLoweringReducerReduceWasmTypeCheckRttClosure_2<StringEscapeAnalysisReducer>,
        >(
            this,
            object,
            rtt.value(),
            config,
            false,
            WasmLoweringReducerReduceWasmTypeCheckRttClosure::<StringEscapeAnalysisReducer> { this_: this, end_label },
            WasmLoweringReducerReduceWasmTypeCheckRttClosure_2::<StringEscapeAnalysisReducer> {
                this_: this,
                end_label,
            },
        );
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label<WordWithBits<32>>, TupleWord32VBool, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, end_label, SourceLocation::current_if_debug()).parts().1;
        result
    }

    #[inline]
    pub unsafe fn should_lower_into_branch(this: *mut Self, ig_index: OpIndex, check: *const WasmTypeCheckOp) -> bool {
        if !WasmTypeCheckOp::rtt(check).base.has_value() || !(*check).base.base.saturated_use_count.is(1) {
            return false;
        }
        // The type check and the branch must be in the same block: this is the
        // only case where the branch using the type check can be found cheaply (it
        // ends the block). This function is called twice: when visiting the type
        // check, to decide whether to skip it, and when visiting the branch, to
        // decide whether to lower the type check into it. Without this condition,
        // a type check in a previous block would be emitted twice: in value form
        // when visited (a dead copy, left for dead-code elimination to remove),
        // and again in the branch.
        let block = GraphVisitor::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::current_input_block(
            &raw mut (*Self::asm(this)).base_reducer_stack,
        );
        if !Block::contains(block, ig_index) {
            return false;
        }
        let branch = Operation::try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(Block::last_operation(
            block,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::input_graph(Self::asm(this)),
        ));
        !branch.is_null() && BranchOp::condition(branch).base.eq(ig_index)
    }

    #[inline]
    pub unsafe fn lower_global_set_or_get(
        this: *mut Self,
        instance: V<WasmTrustedInstanceData>,
        value: V<Any>,
        global: *const WasmGlobal,
        mode: WasmLoweringReducerGlobalMode,
    ) -> OpIndex {
        let is_mutable = (*global).mutability;
        if is_mutable && (*global).imported {
            let buffers = V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET as i32,
            ));
            let offsets = V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET as i32,
            ));
            let buffer = VByteArray::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                buffers.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::any_tagged(),
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                    (*global).mutable_imported_global_index as i32,
                ),
            ));
            let offset_from_tagged_buffer = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::change_uint32_to_uint_ptr(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::load_optional_op_index(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    offsets.base,
                    OptionalOpIndex::from_op_index(OpIndex::invalid()),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::uint32(),
                    FixedIntegerArrayBase::<u32, ByteArray>::offset_of_element_at(
                        (*global).mutable_imported_global_index as i32,
                    ),
                    0,
                )),
            );
            // Note: We need to use `{Load,Store}Op::Kind::tagged_base()` below for
            // correct typing, but that automatically subtracts `HEAP_OBJECT_TAG` so we
            // explicitly add it back as immediate offset.
            // This results in a more compact memory operand (no immediate).
            if matches!(mode, WasmLoweringReducerGlobalMode::Load) {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, buffer.base, OptionalOpIndex::from_op_index(offset_from_tagged_buffer.base), LoadOpKind::tagged_base(), Self::representation_for(this, (*global).type_, true), HEAP_OBJECT_TAG, 0);
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::store_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, buffer.base, OptionalOpIndex::from_op_index(offset_from_tagged_buffer.base), value.base, LoadOpKind::tagged_base(), Self::representation_for(this, (*global).type_, true), if (*global).type_.base.is_ref() { WriteBarrierKind::FullWriteBarrier } else { WriteBarrierKind::NoWriteBarrier }, HEAP_OBJECT_TAG, 0, false, TRUSTED_POINTER_NULL_TAG);
            }
            OpIndex::invalid()
        } else if (*global).type_.base.is_ref() {
            let buffer = V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::TAGGED_GLOBALS_BUFFER_OFFSET as i32,
            ));
            let offset =
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(*(*global).index_in_buffer() as i32);
            if matches!(mode, WasmLoweringReducerGlobalMode::Load) {
                let mut load_kind = LoadOpKind::tagged_base();
                if !is_mutable {
                    load_kind = load_kind.immutable();
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    buffer.base,
                    load_kind,
                    MemoryRepresentation::any_tagged(),
                    offset,
                )
            } else {
                // TODO(jkummerow): Set {WriteBarrierKind::PointerWriteBarrier} when
                // we know that {value} cannot be a Smi.
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::store(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    buffer.base,
                    value.base,
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    WriteBarrierKind::FullWriteBarrier,
                    offset,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
                OpIndex::invalid()
            }
        } else {
            let buffer = V::<ByteArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::UNTAGGED_GLOBALS_BUFFER_OFFSET as i32,
            ));
            let offset = <PrimitiveArrayBase<ByteArray, u8>>::offset_of_element_at(*(*global).index_in_buffer() as i32);
            if matches!(mode, WasmLoweringReducerGlobalMode::Load) {
                let mut load_kind = LoadOpKind::tagged_base();
                if !is_mutable {
                    load_kind = load_kind.immutable();
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    buffer.base,
                    load_kind,
                    Self::representation_for(this, (*global).type_, true),
                    offset,
                )
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::store(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    buffer.base,
                    value.base,
                    LoadOpKind::tagged_base(),
                    Self::representation_for(this, (*global).type_, true),
                    WriteBarrierKind::NoWriteBarrier,
                    offset,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
                OpIndex::invalid()
            }
        }
    }
}

pub const IS_DIRECT_STRING_TAG: i32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducerReduceWasmTypeCastRttClosure<Next> {
    pub this_: *mut WasmLoweringReducer<Next>,
    pub frame_state: OptionalV<EagerFrameState>,
    pub end_label: *mut Label_2,
}

impl
    WasmLoweringReducerReduceWasmTypeCastRttClosure<
        MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>,
    ) {
        if early_exit.result_value {
            if early_exit.negated {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if_not::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, condition, (*this).end_label, rt::zeroed!(tuple_5));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, condition, (*this).end_label, rt::zeroed!(tuple_5));
            }
        } else if early_exit.negated {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_not_eager_frame_state(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(condition.condition()), (*this).frame_state, trap_id::TRAP_ILLEGAL_CAST);
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_eager_frame_state(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(condition.condition()), (*this).frame_state, trap_id::TRAP_ILLEGAL_CAST);
        }
    }
}

impl WasmLoweringReducerReduceWasmTypeCastRttClosure<StringEscapeAnalysisReducer> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>,
    ) {
        if early_exit.result_value {
            if early_exit.negated {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if_not::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, condition, (*this).end_label, rt::zeroed!(tuple_5));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, condition, (*this).end_label, rt::zeroed!(tuple_5));
            }
        } else if early_exit.negated {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_not_eager_frame_state(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(condition.condition()), (*this).frame_state, trap_id::TRAP_ILLEGAL_CAST);
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_eager_frame_state(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(condition.condition()), (*this).frame_state, trap_id::TRAP_ILLEGAL_CAST);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducerReduceWasmTypeCastRttClosure_2<Next> {
    pub this_: *mut WasmLoweringReducer<Next>,
    pub frame_state: OptionalV<EagerFrameState>,
    pub end_label: *mut Label_2,
}

impl
    WasmLoweringReducerReduceWasmTypeCastRttClosure_2<
        MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, condition: V<WordWithBits<32>>) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_not_eager_frame_state(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(condition), (*this).frame_state, trap_id::TRAP_ILLEGAL_CAST);
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, (*this).end_label, rt::zeroed!(tuple_5));
    }
}

impl WasmLoweringReducerReduceWasmTypeCastRttClosure_2<StringEscapeAnalysisReducer> {
    #[inline]
    pub unsafe fn call(this: *const Self, condition: V<WordWithBits<32>>) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_not_eager_frame_state(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(condition), (*this).frame_state, trap_id::TRAP_ILLEGAL_CAST);
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, (*this).end_label, rt::zeroed!(tuple_5));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducerReduceWasmTypeCheckRttClosure<Next> {
    pub this_: *mut WasmLoweringReducer<Next>,
    pub end_label: *mut Label<WordWithBits<32>>,
}

impl
    WasmLoweringReducerReduceWasmTypeCheckRttClosure<
        MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>,
    ) {
        if early_exit.negated {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if_not::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, condition, (*this).end_label, &tuple::<ConstOrVWord32>::from_u_bool(early_exit.result_value));
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, condition, (*this).end_label, &tuple::<ConstOrVWord32>::from_u_bool(early_exit.result_value));
        }
    }
}

impl WasmLoweringReducerReduceWasmTypeCheckRttClosure<StringEscapeAnalysisReducer> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>,
    ) {
        if early_exit.negated {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if_not::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, condition, (*this).end_label, &tuple::<ConstOrVWord32>::from_u_bool(early_exit.result_value));
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, condition, (*this).end_label, &tuple::<ConstOrVWord32>::from_u_bool(early_exit.result_value));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducerReduceWasmTypeCheckRttClosure_2<Next> {
    pub this_: *mut WasmLoweringReducer<Next>,
    pub end_label: *mut Label<WordWithBits<32>>,
}

impl
    WasmLoweringReducerReduceWasmTypeCheckRttClosure_2<
        MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, condition: V<WordWithBits<32>>) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, (*this).end_label, &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(condition));
    }
}

impl WasmLoweringReducerReduceWasmTypeCheckRttClosure_2<StringEscapeAnalysisReducer> {
    #[inline]
    pub unsafe fn call(this: *const Self, condition: V<WordWithBits<32>>) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, (*this).end_label, &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(condition));
    }
}

impl WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>> {
    /// Checks that {map} is the map of a Wasm object (one of the Wasm object
    /// instance types, or a WasmCustomMap); otherwise, the type check fails: this
    /// early exit is passed to {early_exit_handler} (see EmitWasmTypeCheckRtt).
    #[inline]
    pub unsafe fn emit_wasm_object_check<T: Copy>(this: *mut Self, map: V<Map>, early_exit_handler: *mut T)
    where
        T: Call,
    {
        let instance_type = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
        >::load_instance_type_field(
            &raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(
                this,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>,
            map,
        );
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
        >::word32_sub(
            &raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(
                this,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>,
            ConstOrVWord32::from_v(instance_type),
            ConstOrVWord32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
        );
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_end_if_wasm_lowering_reducer(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >::control_flow_helper_bind_if(
                            &raw mut (*WasmLoweringReducer::<
                                MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
                            >::asm(this))
                            .base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                                >,
                            ConditionWithHint::new(
                                AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                                >::uint32_less_than(
                                    &raw mut (*WasmLoweringReducer::<
                                        MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
                                    >::asm(this))
                                    .base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                                        >,
                                    ConstOrVWord32::new(
                                        (instance_types::LAST_WASM_OBJECT_TYPE as u32)
                                            .wrapping_sub(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
                                    ),
                                    ConstOrVWord32::from_v(comparison_value),
                                ),
                                BranchHint::False,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                {
                    <T as Call>::call(
                        early_exit_handler,
                        ConditionWithHint::new(
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                            >::word32_equal(
                                &raw mut (*WasmLoweringReducer::<
                                    MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
                                >::asm(this))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                                    >,
                                ConstOrVWord32::from_v(comparison_value),
                                ConstOrVWord32::new(
                                    (instance_types::WASM_CUSTOM_MAP_TYPE as u32)
                                        .wrapping_sub(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
                                ),
                            ),
                            BranchHint::True,
                        ),
                        EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>> {
                            negated: true,
                            result_value: false,
                            _of: std::marker::PhantomData,
                        },
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_finish_if_block_wasm_lowering_reducer(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
    }

    /// Emits the checks of a type check or cast against {rtt}. Each check that
    /// can determine the result early is passed to {early_exit_handler}, with its
    /// condition and an EarlyExitConfig. The last comparison, which determines
    /// the result otherwise, is passed to {result_handler}.
    /// With {skip_failing_null_check}, there is no check for null when null
    /// fails the type check (for casts with --wasm-skip-null-checks).
    #[inline]
    pub unsafe fn emit_wasm_type_check_rtt<EarlyExitHandler: Copy, ResultHandler: Copy>(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        mut early_exit_handler: EarlyExitHandler,
        result_handler: ResultHandler,
    ) where
        EarlyExitHandler: Call,
        ResultHandler: Call_3,
    {
        let rtt_depth = get_subtyping_depth((*this).module, config.to.ref_index());
        let object_can_be_i31 = config.from.base.can_be_i31();
        let is_cast_from_any = config.from.base.is_reference_to(generic_kind::ANY);
        // Non-shared anyref may contain shared objects.
        let shared_base = StrongAlias::<SharedFlagTag, bool>::from_move(
            (*V8_FLAGS.p()).wasm_shared.to_bool()
                && (*StrongAlias::<SharedFlagTag, bool>::to_bool(&config.from.base.is_shared())
                    || config.from.base.is_reference_to(generic_kind::ANY)),
        );
        let only_needs_not_smi_check = !config.to.base.can_be_i31()
            && is_heap_subtype_of(config.from.as_non_i31().heap_type(), config.to.heap_type(), (*this).module)
            && !(TypeDefinition::has_descriptor(WasmModule::type_((*this).module, config.to.ref_index()))
                && matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly));
        if config.from.base.is_nullable()
            && if config.to.base.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            <EarlyExitHandler as Call>::call(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_null(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, WASM_ANY_REF.base.to_value_type()), BranchHint::False), EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>> { negated: false, result_value: config.to.base.is_nullable(), _of: std::marker::PhantomData });
        }
        if only_needs_not_smi_check {
            <ResultHandler as Call_3>::call(
                &raw const result_handler,
                if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_equal(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_smi(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object)), ConstOrVWord32::new(0))
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::word32_constant_i32(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, 1)
                },
            );
            return;
        }
        if object_can_be_i31 {
            <EarlyExitHandler as Call>::call(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::is_smi(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object), BranchHint::None), EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>> { negated: false, result_value: config.to.base.can_be_i31(), _of: std::marker::PhantomData });
        }
        let map = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_map_field(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, object, shared_base);
        if matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly) {
            <ResultHandler as Call_3>::call(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::tagged_equal(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, V::<UnionHeapObject>::from_v_map(map), V::<UnionHeapObject>::from_v_map(rtt)));
        } else if matches!(config.exactness, SubtypeCheckExactness::ExactMatchLastSupertype) {
            // This only used for custom descriptors, and only structs can have them.
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::emit_wasm_object_check::<EarlyExitHandler>(this, map, &raw mut early_exit_handler);
            }
            let maybe_match = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::load_immediate_super_rtt(this, map);
            <ResultHandler as Call_3>::call(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::tagged_equal(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, V::<UnionHeapObject>::from_v_object(maybe_match), V::<UnionHeapObject>::from_v_map(rtt)));
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            <EarlyExitHandler as Call>::call(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::tagged_equal(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, V::<UnionHeapObject>::from_v_map(map), V::<UnionHeapObject>::from_v_map(rtt)), BranchHint::True), EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>> { negated: false, result_value: true, _of: std::marker::PhantomData });
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::emit_wasm_object_check::<EarlyExitHandler>(this, map, &raw mut early_exit_handler);
            }
            let type_info = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::load_wasm_type_info(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, map);
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
                let supertypes_length = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                >::untag_smi(
                    &raw mut (*WasmLoweringReducer::<
                        MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
                    >::asm(this))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    V::<Smi>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                    >::load(
                        &raw mut (*WasmLoweringReducer::<
                            MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
                        >::asm(this))
                        .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                            >,
                        type_info.base,
                        LoadOpKind::tagged_base().immutable(),
                        MemoryRepresentation::tagged_signed(),
                        offset_of!(WasmTypeInfo, supertypes_length) as i32,
                    )),
                );
                <EarlyExitHandler as Call>::call(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::uint32_less_than(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::new(rtt_depth as u32), ConstOrVWord32::from_v(supertypes_length)), BranchHint::True), EarlyExitConfig::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>> { negated: true, result_value: false, _of: std::marker::PhantomData });
            }
            let maybe_match =
                V::<Object>::from_op_index(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                >::load(
                    &raw mut (*WasmLoweringReducer::<
                        MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
                    >::asm(this))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    type_info.base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    WasmTypeInfo::SUPERTYPES_OFFSET.wrapping_add(TAGGED_SIZE.wrapping_mul(rtt_depth)),
                ));
            <ResultHandler as Call_3>::call(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::tagged_equal(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, V::<UnionHeapObject>::from_v_object(maybe_match), V::<UnionHeapObject>::from_v_map(rtt)));
        }
    }
}

impl WasmLoweringReducer<StringEscapeAnalysisReducer> {
    #[inline]
    pub unsafe fn emit_wasm_object_check<T: Copy>(this: *mut Self, map: V<Map>, early_exit_handler: *mut T)
    where
        T: Call_2,
    {
        let instance_type = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::load_instance_type_field(
            &raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            map,
        );
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::word32_sub(
            &raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            ConstOrVWord32::from_v(instance_type),
            ConstOrVWord32::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
        );
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_end_if_wasm_lowering_reducer(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut state);
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >::control_flow_helper_bind_if(
                        &raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                            >,
                        ConditionWithHint::new(
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                            >::uint32_less_than(
                                &raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this))
                                    .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                                    >,
                                ConstOrVWord32::new(
                                    (instance_types::LAST_WASM_OBJECT_TYPE as u32)
                                        .wrapping_sub(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
                                ),
                                ConstOrVWord32::from_v(comparison_value),
                            ),
                            BranchHint::False,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    <T as Call_2>::call(
                        early_exit_handler,
                        ConditionWithHint::new(
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                            >::word32_equal(
                                &raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this))
                                    .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                                    >,
                                ConstOrVWord32::from_v(comparison_value),
                                ConstOrVWord32::new(
                                    (instance_types::WASM_CUSTOM_MAP_TYPE as u32)
                                        .wrapping_sub(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
                                ),
                            ),
                            BranchHint::True,
                        ),
                        EarlyExitConfig::<StringEscapeAnalysisReducer> {
                            negated: true,
                            result_value: false,
                            _of: std::marker::PhantomData,
                        },
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_finish_if_block_wasm_lowering_reducer(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn emit_wasm_type_check_rtt<EarlyExitHandler: Copy, ResultHandler: Copy>(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        mut early_exit_handler: EarlyExitHandler,
        result_handler: ResultHandler,
    ) where
        EarlyExitHandler: Call_2,
        ResultHandler: Call_4,
    {
        let rtt_depth = get_subtyping_depth((*this).module, config.to.ref_index());
        let object_can_be_i31 = config.from.base.can_be_i31();
        let is_cast_from_any = config.from.base.is_reference_to(generic_kind::ANY);
        // Non-shared anyref may contain shared objects.
        let shared_base = StrongAlias::<SharedFlagTag, bool>::from_move(
            (*V8_FLAGS.p()).wasm_shared.to_bool()
                && (*StrongAlias::<SharedFlagTag, bool>::to_bool(&config.from.base.is_shared())
                    || config.from.base.is_reference_to(generic_kind::ANY)),
        );
        let only_needs_not_smi_check = !config.to.base.can_be_i31()
            && is_heap_subtype_of(config.from.as_non_i31().heap_type(), config.to.heap_type(), (*this).module)
            && !(TypeDefinition::has_descriptor(WasmModule::type_((*this).module, config.to.ref_index()))
                && matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly));
        if config.from.base.is_nullable()
            && if config.to.base.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            <EarlyExitHandler as Call_2>::call(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_null(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, WASM_ANY_REF.base.to_value_type()), BranchHint::False), EarlyExitConfig::<StringEscapeAnalysisReducer> { negated: false, result_value: config.to.base.is_nullable(), _of: std::marker::PhantomData });
        }
        if only_needs_not_smi_check {
            <ResultHandler as Call_4>::call(
                &raw const result_handler,
                if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_equal(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_smi(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object)), ConstOrVWord32::new(0))
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_constant_i32(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, 1)
                },
            );
            return;
        }
        if object_can_be_i31 {
            <EarlyExitHandler as Call_2>::call(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::is_smi(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object), BranchHint::None), EarlyExitConfig::<StringEscapeAnalysisReducer> { negated: false, result_value: config.to.base.can_be_i31(), _of: std::marker::PhantomData });
        }
        let map = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_map_field(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, object, shared_base);
        if matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly) {
            <ResultHandler as Call_4>::call(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::tagged_equal(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<UnionHeapObject>::from_v_map(map), V::<UnionHeapObject>::from_v_map(rtt)));
        } else if matches!(config.exactness, SubtypeCheckExactness::ExactMatchLastSupertype) {
            // This only used for custom descriptors, and only structs can have them.
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::emit_wasm_object_check::<EarlyExitHandler>(this, map, &raw mut early_exit_handler);
            }
            let maybe_match = WasmLoweringReducer::<StringEscapeAnalysisReducer>::load_immediate_super_rtt(this, map);
            <ResultHandler as Call_4>::call(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::tagged_equal(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<UnionHeapObject>::from_v_object(maybe_match), V::<UnionHeapObject>::from_v_map(rtt)));
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            <EarlyExitHandler as Call_2>::call(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::tagged_equal(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<UnionHeapObject>::from_v_map(map), V::<UnionHeapObject>::from_v_map(rtt)), BranchHint::True), EarlyExitConfig::<StringEscapeAnalysisReducer> { negated: false, result_value: true, _of: std::marker::PhantomData });
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::emit_wasm_object_check::<EarlyExitHandler>(this, map, &raw mut early_exit_handler);
            }
            let type_info = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::load_wasm_type_info(
                &raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                map,
            );
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
                let supertypes_length = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::untag_smi(
                    &raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    V::<Smi>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >::load(
                        &raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                            >,
                        type_info.base,
                        LoadOpKind::tagged_base().immutable(),
                        MemoryRepresentation::tagged_signed(),
                        offset_of!(WasmTypeInfo, supertypes_length) as i32,
                    )),
                );
                <EarlyExitHandler as Call_2>::call(&raw const early_exit_handler, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::uint32_less_than(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::new(rtt_depth as u32), ConstOrVWord32::from_v(supertypes_length)), BranchHint::True), EarlyExitConfig::<StringEscapeAnalysisReducer> { negated: true, result_value: false, _of: std::marker::PhantomData });
            }
            let maybe_match = V::<Object>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::load(
                &raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                type_info.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTypeInfo::SUPERTYPES_OFFSET.wrapping_add(TAGGED_SIZE.wrapping_mul(rtt_depth)),
            ));
            <ResultHandler as Call_4>::call(&raw const result_handler, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::tagged_equal(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<UnionHeapObject>::from_v_object(maybe_match), V::<UnionHeapObject>::from_v_map(rtt)));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducerBranchOnWasmTypeCheckRttClosure<Next> {
    pub this_: *mut WasmLoweringReducer<Next>,
    pub if_true: *mut Block,
    pub if_false: *mut Block,
}

impl
    WasmLoweringReducerBranchOnWasmTypeCheckRttClosure<
        MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>,
    ) {
        let target: *mut Block = if early_exit.result_value { (*this).if_true } else { (*this).if_false };
        if early_exit.negated {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::goto_if_not(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, condition, target);
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::goto_if(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, condition, target);
        }
    }
}

impl WasmLoweringReducerBranchOnWasmTypeCheckRttClosure<StringEscapeAnalysisReducer> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>,
    ) {
        let target: *mut Block = if early_exit.result_value { (*this).if_true } else { (*this).if_false };
        if early_exit.negated {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::goto_if_not(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, condition, target);
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::goto_if(
                &raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm((*this).this_)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                condition,
                target,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducerBranchOnWasmTypeCheckRttClosure_2<Next> {
    pub this_: *mut WasmLoweringReducer<Next>,
    pub if_true: *mut Block,
    pub if_false: *mut Block,
    pub hint: BranchHint,
}

impl
    WasmLoweringReducerBranchOnWasmTypeCheckRttClosure_2<
        MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, condition: V<WordWithBits<32>>) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::branch(
            &raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(
                (*this).this_,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>,
            ConditionWithHint::new(condition, (*this).hint),
            (*this).if_true,
            (*this).if_false,
        );
    }
}

impl WasmLoweringReducerBranchOnWasmTypeCheckRttClosure_2<StringEscapeAnalysisReducer> {
    #[inline]
    pub unsafe fn call(this: *const Self, condition: V<WordWithBits<32>>) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::branch(
            &raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm((*this).this_)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            ConditionWithHint::new(condition, (*this).hint),
            (*this).if_true,
            (*this).if_false,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RejectNonWasmObjectClosure<Next> {
    pub this_: *mut WasmLoweringReducer<Next>,
    pub result_label: *mut Label<WordWithBits<32>>,
}

impl RejectNonWasmObjectClosure<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>,
    ) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if_not::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, condition, (*this).result_label, &tuple::<ConstOrVWord32>::from_u_i32(0));
    }
}

impl RejectNonWasmObjectClosure<StringEscapeAnalysisReducer> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>,
    ) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if_not::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, condition, (*this).result_label, &tuple::<ConstOrVWord32>::from_u_i32(0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapOnNonWasmObjectClosure<Next> {
    pub this_: *mut WasmLoweringReducer<Next>,
    pub frame_state: OptionalV<EagerFrameState>,
}

impl TrapOnNonWasmObjectClosure<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>,
    ) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::trap_if_not_eager_frame_state(&raw mut (*WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, ConstOrVWord32::from_v(condition.condition()), (*this).frame_state, trap_id::TRAP_ILLEGAL_CAST);
    }
}

impl TrapOnNonWasmObjectClosure<StringEscapeAnalysisReducer> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>,
    ) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::trap_if_not_eager_frame_state(&raw mut (*WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(condition.condition()), (*this).frame_state, trap_id::TRAP_ILLEGAL_CAST);
    }
}

pub trait Asm<T>: Sized {
    unsafe fn asm(this: *mut Self) -> *mut T;
}

impl Asm<AssemblerWasmLoweringReducerMachineOptimizationReducer>
    for WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>
{
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerMachineOptimizationReducer {
        WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::asm(this)
    }
}

impl Asm<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer> for WasmLoweringReducer<StringEscapeAnalysisReducer> {
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer {
        WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)
    }
}

pub trait Call: Sized {
    unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>,
    );
}

pub trait Call_2: Sized {
    unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>,
    );
}

impl Call
    for WasmLoweringReducerReduceWasmTypeCastRttClosure<
        MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>,
    ) {
        WasmLoweringReducerReduceWasmTypeCastRttClosure::<
            MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
        >::call(this, condition, early_exit)
    }
}

impl Call_2 for WasmLoweringReducerReduceWasmTypeCastRttClosure<StringEscapeAnalysisReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>,
    ) {
        WasmLoweringReducerReduceWasmTypeCastRttClosure::<StringEscapeAnalysisReducer>::call(
            this, condition, early_exit,
        )
    }
}

pub trait Call_3: Sized {
    unsafe fn call(this: *const Self, condition: V<WordWithBits<32>>);
}

pub trait Call_4: Sized {
    unsafe fn call(this: *const Self, condition: V<WordWithBits<32>>);
}

impl Call_3
    for WasmLoweringReducerReduceWasmTypeCastRttClosure_2<
        MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, condition: V<WordWithBits<32>>) {
        WasmLoweringReducerReduceWasmTypeCastRttClosure_2::<
            MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
        >::call(this, condition)
    }
}

impl Call_4 for WasmLoweringReducerReduceWasmTypeCastRttClosure_2<StringEscapeAnalysisReducer> {
    #[inline(always)]
    unsafe fn call(this: *const Self, condition: V<WordWithBits<32>>) {
        WasmLoweringReducerReduceWasmTypeCastRttClosure_2::<StringEscapeAnalysisReducer>::call(this, condition)
    }
}

impl Call
    for WasmLoweringReducerReduceWasmTypeCheckRttClosure<
        MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>,
    ) {
        WasmLoweringReducerReduceWasmTypeCheckRttClosure::<
            MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
        >::call(this, condition, early_exit)
    }
}

impl Call_2 for WasmLoweringReducerReduceWasmTypeCheckRttClosure<StringEscapeAnalysisReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>,
    ) {
        WasmLoweringReducerReduceWasmTypeCheckRttClosure::<StringEscapeAnalysisReducer>::call(
            this, condition, early_exit,
        )
    }
}

impl Call_3
    for WasmLoweringReducerReduceWasmTypeCheckRttClosure_2<
        MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, condition: V<WordWithBits<32>>) {
        WasmLoweringReducerReduceWasmTypeCheckRttClosure_2::<
            MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
        >::call(this, condition)
    }
}

impl Call_4 for WasmLoweringReducerReduceWasmTypeCheckRttClosure_2<StringEscapeAnalysisReducer> {
    #[inline(always)]
    unsafe fn call(this: *const Self, condition: V<WordWithBits<32>>) {
        WasmLoweringReducerReduceWasmTypeCheckRttClosure_2::<StringEscapeAnalysisReducer>::call(this, condition)
    }
}

pub trait EmitWasmObjectCheck<T, EarlyExitHandler>: Sized {
    unsafe fn emit_wasm_object_check(this: *mut Self, map: V<Map>, early_exit_handler: *mut T);
}

impl<T: Copy, U: Copy> EmitWasmObjectCheck<T, U>
    for WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>
where
    T: Call,
{
    #[inline(always)]
    unsafe fn emit_wasm_object_check(this: *mut Self, map: V<Map>, early_exit_handler: *mut T) {
        WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::emit_wasm_object_check::<T>(this, map, early_exit_handler)
    }
}

impl<T: Copy, U: Copy> EmitWasmObjectCheck<T, U> for WasmLoweringReducer<StringEscapeAnalysisReducer>
where
    T: Call_2,
{
    #[inline(always)]
    unsafe fn emit_wasm_object_check(this: *mut Self, map: V<Map>, early_exit_handler: *mut T) {
        WasmLoweringReducer::<StringEscapeAnalysisReducer>::emit_wasm_object_check::<T>(this, map, early_exit_handler)
    }
}

pub trait EmitWasmTypeCheckRtt<EarlyExitHandler, ResultHandler>: Sized {
    unsafe fn emit_wasm_type_check_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        early_exit_handler: EarlyExitHandler,
        result_handler: ResultHandler,
    );
}

impl<EarlyExitHandler: Copy, ResultHandler: Copy> EmitWasmTypeCheckRtt<EarlyExitHandler, ResultHandler>
    for WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>
where
    EarlyExitHandler: Call,
    ResultHandler: Call_3,
{
    #[inline(always)]
    unsafe fn emit_wasm_type_check_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        early_exit_handler: EarlyExitHandler,
        result_handler: ResultHandler,
    ) {
        WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::emit_wasm_type_check_rtt::<EarlyExitHandler, ResultHandler>(this, object, rtt, config, skip_failing_null_check, early_exit_handler, result_handler)
    }
}

impl<EarlyExitHandler: Copy, ResultHandler: Copy> EmitWasmTypeCheckRtt<EarlyExitHandler, ResultHandler>
    for WasmLoweringReducer<StringEscapeAnalysisReducer>
where
    EarlyExitHandler: Call_2,
    ResultHandler: Call_4,
{
    #[inline(always)]
    unsafe fn emit_wasm_type_check_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        early_exit_handler: EarlyExitHandler,
        result_handler: ResultHandler,
    ) {
        WasmLoweringReducer::<StringEscapeAnalysisReducer>::emit_wasm_type_check_rtt::<EarlyExitHandler, ResultHandler>(
            this,
            object,
            rtt,
            config,
            skip_failing_null_check,
            early_exit_handler,
            result_handler,
        )
    }
}

impl Call
    for WasmLoweringReducerBranchOnWasmTypeCheckRttClosure<
        MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>,
    ) {
        WasmLoweringReducerBranchOnWasmTypeCheckRttClosure::<
            MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
        >::call(this, condition, early_exit)
    }
}

impl Call_2 for WasmLoweringReducerBranchOnWasmTypeCheckRttClosure<StringEscapeAnalysisReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>,
    ) {
        WasmLoweringReducerBranchOnWasmTypeCheckRttClosure::<StringEscapeAnalysisReducer>::call(
            this, condition, early_exit,
        )
    }
}

impl Call_3
    for WasmLoweringReducerBranchOnWasmTypeCheckRttClosure_2<
        MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, condition: V<WordWithBits<32>>) {
        WasmLoweringReducerBranchOnWasmTypeCheckRttClosure_2::<
            MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>,
        >::call(this, condition)
    }
}

impl Call_4 for WasmLoweringReducerBranchOnWasmTypeCheckRttClosure_2<StringEscapeAnalysisReducer> {
    #[inline(always)]
    unsafe fn call(this: *const Self, condition: V<WordWithBits<32>>) {
        WasmLoweringReducerBranchOnWasmTypeCheckRttClosure_2::<StringEscapeAnalysisReducer>::call(this, condition)
    }
}

impl Call for RejectNonWasmObjectClosure<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>,
    ) {
        RejectNonWasmObjectClosure::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::call(
            this, condition, early_exit,
        )
    }
}

impl Call_2 for RejectNonWasmObjectClosure<StringEscapeAnalysisReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>,
    ) {
        RejectNonWasmObjectClosure::<StringEscapeAnalysisReducer>::call(this, condition, early_exit)
    }
}

impl Call for TrapOnNonWasmObjectClosure<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>,
    ) {
        TrapOnNonWasmObjectClosure::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::call(
            this, condition, early_exit,
        )
    }
}

impl Call_2 for TrapOnNonWasmObjectClosure<StringEscapeAnalysisReducer> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        condition: ConditionWithHint,
        early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>,
    ) {
        TrapOnNonWasmObjectClosure::<StringEscapeAnalysisReducer>::call(this, condition, early_exit)
    }
}
