// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-lowering-reducer.h

use std::marker::PhantomData;
use crate::instance_types;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{eq_value_value, optional_2};
use crate::lib::tuple::{
    TupleBoolObjectWord32, TupleConstOrV, TupleObjectWord32ConstOrV, TupleObjectWord32V, TupleObjectWord64ConstOrV,
    TupleV, tuple_0,
};
use crate::lib::utility::pair;
use crate::src::base::logging::{unimplemented, unreachable};
use crate::src::base::strong_alias::{CanThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::{List1MachineLoweringReducer, List1ReducerBase};
use crate::src::codegen::atomic_memory_order::{AtomicMemoryOrder, atomic_memory_order};
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint, OBJECT_ALIGNMENT, TAGGED_SIZE};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{TrapId, trap_id};
use crate::src::compiler::globals::{MINUS_ZERO_BITS, MemoryAccessKind};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
    Bind, Bind_2, ConditionWithHint, ControlFlowHelperIfStateWasmLoweringReducerMachineOptimizationReducer,
    ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer, EmitProjectionReducer, Goto, GotoIf,
    GotoIfNot, GotoIfNotWithAssembler, GotoIfNotWithAssemblerObject, GotoIfWithAssembler, GotoIfWithAssemblerTuple,
    GotoTuple_2, GraphEmitter, Label, LabelBase, LabelBaseLikelyness, LabelBaseObject, LabelBase_2, LoopLabelObject,
    ReduceIfReachableBranch, ReduceIfReachableChange, ReduceIfReachableComparison, ReduceIfReachableConstant,
    ReduceIfReachableIsNull, ReduceIfReachableLoad, ReduceIfReachableLoadExternalPointer, ReduceIfReachableShift,
    ReduceIfReachableStore, ReduceIfReachableTaggedBitcast, ReduceIfReachableTrapIf, ReduceIfReachableWordBinop,
    ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::WasmRefFuncArguments;
use crate::src::compiler::turboshaft::copying_phase::{
    GraphVisitor, ReduceAnyConvertExtern, ReduceArrayAtomicRmw, ReduceArrayGet, ReduceArrayLength, ReduceArraySet,
    ReduceAssertNotNull, ReduceExternConvertAny, ReduceGlobalGet, ReduceGlobalSet, ReduceIsNull, ReduceIsRootConstant,
    ReduceNull, ReduceRootConstant, ReduceRttCanon, ReduceStringAsWtf16, ReduceStringPrepareForGetCodeUnit,
    ReduceStructAtomicRmw, ReduceStructGet, ReduceStructSet, ReduceWasmAllocateArray, ReduceWasmAllocateStruct,
    ReduceWasmRefFunc, ReduceWasmTypeAnnotation, ReduceWasmTypeCast, ReduceWasmTypeCheck,
};
use crate::src::compiler::turboshaft::define_assembler_macros::{goto, goto_if, goto_if_3, goto_if_not_3};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV, EagerFrameState, None_, OpIndex, OptionalOpIndex, OptionalV, V, Word, Word32, Word64,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    ArraySetOpKind, AtomicRMWOpBinOp, BranchOp, LoadOpKind, OperationT, StructGetOp, StructSetOpKind, WasmTypeCheckOp,
};
use crate::src::compiler::turboshaft::phase::TurboshaftPipelineKind;
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::required_optimization_reducer::{Construct_3, Destroy_6};
use crate::src::compiler::turboshaft::runtime_call_descriptors::{WasmExternConvertAny, WasmExternConvertAnyArguments};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_assembler_helpers::load_immutable_instance_field;
use crate::src::compiler::wasm_compiler_definitions::{
    CHAR_WIDTH_BAILOUT_SENTINEL, CheckForNull, NullCheckStrategy, SubtypeCheckExactness, WasmTypeCheckConfig,
};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::memory_chunk::MemoryChunkFlag;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedUInt32Array, PrimitiveArrayBase};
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
use crate::src::objects::union::{MaybeObject, Union, Union3};
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::trap_handler::trap_handler::is_trap_handler_enabled;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{
    ModuleTypeIndex, ValueKind, ValueType, WASM_ANY_REF, WASM_EXN_REF, WASM_EXTERN_REF, WASM_I32, WASM_REF_I31,
    WASM_STRING_REF, generic_kind, is_null_kind,
};
use crate::src::wasm::wasm_constants::{
    INT31_MAX_VALUE, INT31_MIN_VALUE, MAX_STRUCT_FIELD_INDEX_FOR_IMPLICIT_NULL_CHECK, MINIMUM_SUPERTYPE_ARRAY_SIZE,
};
use crate::src::wasm::wasm_module::{WasmGlobal, WasmModule, get_subtyping_depth};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmCustomMapWrapper, WasmFuncRef, WasmNull, WasmStruct, WasmTrustedInstanceData,
    WasmTypeInfo,
};
use crate::src::wasm::wasm_subtyping::{is_heap_subtype_of, is_subtype_of_value_type};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer<Next> {
    pub base: Next,
    pub module: Ptr<WasmModule>,
    /// Wasm-in-JS inlining runs in the JS pipeline where we cannot use the
    /// trap handler. For these cases, `is_wasm()` ensures we use explicit checks.
    pub null_check_strategy: NullCheckStrategy,
}

rt::derives!([Next: Copy] WasmLoweringReducer<Next>, base: Next);

impl
    WasmLoweringReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        MachineOptimizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
        >::construct(self);
        self.m().module = self.asm().data().wasm_module();
        self.m().null_check_strategy = if is_trap_handler_enabled() && self.asm().data().is_wasm() {
            NullCheckStrategy::TrapHandler
        } else {
            NullCheckStrategy::Explicit
        };
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        MachineOptimizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerWasmLoweringReducerMachineOptimizationReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn reduce_global_get(&self, instance: V<WasmTrustedInstanceData>, global: Ptr<WasmGlobal>) -> V<Any> {
        V::from_op_index(
            self.lower_global_set_or_get::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(
                instance,
                V::from_op_index(OpIndex::invalid()),
                global,
                WasmLoweringReducerGlobalMode::Load,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_global_set(
        &self,
        instance: V<WasmTrustedInstanceData>,
        value: V<Any>,
        global: Ptr<WasmGlobal>,
    ) -> OpIndex {
        self.lower_global_set_or_get::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(
            instance,
            value,
            global,
            WasmLoweringReducerGlobalMode::Store,
        )
    }

    #[inline]
    // DCHECK(RootsTable::is_immortal_immovable(index));
    pub unsafe fn reduce_root_constant(&self, index: RootIndex) -> OpIndex {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .load(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .load_root_register(),
                LoadOpKind::raw_aligned().immutable(),
                MemoryRepresentation::any_uncompressed_tagged(),
                IsolateData::root_slot_offset(index),
            )
    }

    #[inline]
    pub unsafe fn reduce_is_root_constant(&self, object: OpIndex, index: RootIndex) -> V<Word32> {
        if RootsTable::is_read_only(index) {
            let root = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .bitcast_word_ptr_to_tagged::<Object>(ConstOrV::from_v(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .uint_ptr_constant(crate::static_roots::AddressOf(index) as usize),
            ));
            return rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .tagged_equal(V::from_op_index(object), V::from_v_object(root));
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .tagged_equal(
                V::from_op_index(object),
                V::from_v_heap_object(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .root_constant_with_index(index),
                ),
            )
    }

    #[inline]
    pub unsafe fn reduce_null(&self, type_: ValueType) -> OpIndex {
        let index: RootIndex = if type_.use_wasm_null() { RootIndex::WasmNull } else { RootIndex::NullValue };
        self.reduce_root_constant(index)
    }

    #[inline]
    pub unsafe fn reduce_is_null(&self, object: OpIndex, type_: ValueType) -> V<Word32> {
        let index: RootIndex = if type_.use_wasm_null() { RootIndex::WasmNull } else { RootIndex::NullValue };
        self.reduce_is_root_constant(object, index)
    }

    #[inline]
    pub unsafe fn reduce_assert_not_null(
        &self,
        object: V<Object>,
        frame_state: OptionalV<EagerFrameState>,
        type_: ValueType,
        trap_id: TrapId,
    ) -> V<Object> {
        if trap_id == trap_id::TRAP_NULL_DEREFERENCE {
            if V8_FLAGS.wasm_skip_null_checks.to_value() {
                return object;
            }
            // Use an explicit null check if
            // (1) we cannot use trap handler or
            // (2) the object might be a Smi (anyref, externref, exnref) or
            // (3) null checks for the object's type must check for JS null.
            let use_explicit_check = matches!(self.null_check_strategy, NullCheckStrategy::Explicit)
                || type_.can_be_i31()
                || is_subtype_of_value_type(
                    WASM_EXN_REF.as_non_null().to_value_type(),
                    type_.as_non_shared(),
                    self.module,
                )
                || !type_.use_wasm_null();
            if !use_explicit_check {
                let mut load_kind = LoadOpKind::trap_on_null();
                if *type_.is_shared().to_ref() {
                    load_kind = load_kind.shared_base();
                }
                if !V8_FLAGS.wasm_stringref.to_value()
                    || !is_subtype_of_value_type(
                        WASM_STRING_REF.as_non_null().to_value_type(),
                        type_.as_non_shared(),
                        self.module,
                    )
                {
                    load_kind = load_kind.immutable();
                }
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .load(
                    object.base,
                    load_kind,
                    MemoryRepresentation::tagged_pointer(),
                    offset_of!(HeapObject, map) as i32,
                );
                return object;
            }
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .trap_if_eager_frame_state(
                ConstOrV::from_v(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    ))
                    .is_null(object, type_),
                ),
                frame_state,
                trap_id,
            );
        object
    }

    #[inline]
    pub unsafe fn reduce_rtt_canon(&self, rtts: V<FixedArray>, type_index: ModuleTypeIndex) -> V<Map> {
        let map_offset = FixedArray::offset_of_data_start_fixed_array()
            .wrapping_add((type_index.index as i32).wrapping_mul(TAGGED_SIZE));
        V::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .load(
                rtts.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::any_tagged(),
                map_offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check(
        &self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<Word32> {
        if rtt.has_value() {
            self.reduce_wasm_type_check_rtt::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(
                object, rtt, config,
            )
        } else {
            self.reduce_wasm_type_check_abstract::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(object, config)
        }
    }

    /// A type check whose only use is the branch ending its block (br_on_cast,
    /// br_on_cast_fail, or an `if` on a ref.test) is lowered directly into that
    /// branch, rather than into a Phi of the results of the different checks
    /// that the branch then tests: each comparison then ends up in the same block
    /// as the branch that uses it, which the InstructionSelector can combine.
    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_check(
        &self,
        ig_index: V<Word32>,
        check: Ptr<WasmTypeCheckOp>,
    ) -> V<Word32> {
        if self.should_lower_into_branch(ig_index.base, check) {
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::reduce_input_graph_wasm_type_check_wasm_type_check_op_2::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase, MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>(self, ig_index.base, check))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(&self, ig_index: V<None_>, branch: Ptr<BranchOp>) -> V<None_> {
        let check = self
            .asm()
            .input_graph()
            .get(branch.condition().base)
            .try_cast::<WasmTypeCheckOp, { OperationT::<WasmTypeCheckOp>::OPCODE as u8 }>();
        if check.is_null() || !self.should_lower_into_branch(branch.condition().base, check) {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            >::reduce_input_graph_branch::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                List1ReducerBase,
                WasmLoweringReducer<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                >,
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            >(self, ig_index.base, branch));
        }
        // The type check was skipped when visiting it.
        // DCHECK(!__ template MapToNewGraph<true>(branch.condition()).valid());
        self.branch_on_wasm_type_check_rtt::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >
            )
            .map_to_new_graph_v::<false, _, AssemblerWasmLoweringReducerMachineOptimizationReducer>(check.object(), -1),
            rt::base_after!(
                self.asm(),
                AssemblerData,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >
            )
            .map_to_new_graph_v::<false, _, AssemblerWasmLoweringReducerMachineOptimizationReducer>(
                check.rtt().value(),
                -1,
            ),
            check.config,
            rt::base_after!(
                self.asm(),
                AssemblerData,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >
            )
            .map_to_new_graph(branch.if_true),
            rt::base_after!(
                self.asm(),
                AssemblerData,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >
            )
            .map_to_new_graph(branch.if_false),
            branch.hint,
        );
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast(
        &self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        if rtt.has_value() {
            self.reduce_wasm_type_cast_rtt::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(
                object,
                rtt,
                frame_state,
                config,
            )
        } else {
            self.reduce_wasm_type_cast_abstract::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(object, frame_state, config)
        }
    }

    #[inline]
    pub unsafe fn reduce_any_convert_extern(
        &self,
        object: V<Object>,
        is_shared: SharedFlag,
        is_nullable: bool,
    ) -> V<Object> {
        rt::object!(
            end_label = Label::<LabelBase<false, Object>>::construct_assembler_ptr_2(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            null_label = Label::<LabelBase_2<false>>::construct_assembler_ptr_2(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            smi_label = Label::<LabelBase_2<false>>::construct_assembler_ptr_2(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            int_to_smi_label = Label::<LabelBase_2<false>>::construct_assembler_ptr_2(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            heap_number_label = Label::<LabelBase_2<false>>::construct_assembler_ptr_2(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            custom_map_wrapper_label = Label::<LabelBase_2<false>>::construct_assembler_ptr_2(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if is_nullable {
            goto_if!(
                self,
                ConditionWithHint::new(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    ))
                    .is_null(object, WASM_EXTERN_REF.to_value_type()),
                    BranchHint::None
                ),
                null_label,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            );
        }
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .is_smi(object),
                BranchHint::None
            ),
            smi_label,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        );
        // We don't need to mark the object as potentially-shared because we put
        // TSan annotations on the any->extern conversion.
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .has_instance_type(object, instance_types::HEAP_NUMBER_TYPE, SharedFlag::new(false)),
                BranchHint::None
            ),
            heap_number_label,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        );
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .has_instance_type(
                    object,
                    instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
                    SharedFlag::new(false)
                ),
                BranchHint::None
            ),
            custom_map_wrapper_label,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        );
        // For anything else, just pass through the value.
        goto!(self, end_label, object, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer);
        if is_nullable {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .control_flow_helper_bind_label(null_label, SourceLocation::current_if_debug())
            .parts();
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .control_flow_helper_goto(
                end_label,
                Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, HeapObject>(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .null(WASM_ANY_REF.to_value_type()),
                )),
            );
        }
        // Canonicalize SMI.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .control_flow_helper_bind_label(smi_label, SourceLocation::current_if_debug())
            .parts();
        goto!(self, end_label, object, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer);
        // Convert HeapNumber to SMI if possible.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .control_flow_helper_bind_label(heap_number_label, SourceLocation::current_if_debug())
            .parts();
        let float_value = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .load_heap_number_value(V::cast(object));
        // Check range of float value.
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .float64_less_than(
                    ConstOrV::from_v(float_value),
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .float64_constant_f64(INT31_MIN_VALUE as f64)
                    )
                ),
                BranchHint::None
            ),
            end_label,
            object,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        );
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .float64_less_than(
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .float64_constant_f64(INT31_MAX_VALUE as f64)
                    ),
                    ConstOrV::from_v(float_value)
                ),
                BranchHint::None
            ),
            end_label,
            object,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        );
        // Check if value is -0.
        let float_bits = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .bitcast_float64_to_word64(ConstOrV::from_v(float_value));
        let is_minus_zero = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .word64_equal(
            ConstOrV::from_v(float_bits),
            ConstOrV::<Word64, usize, optional_2<usize>>::new(MINUS_ZERO_BITS as usize),
        );
        goto_if_3!(
            self,
            ConditionWithHint::new(is_minus_zero, BranchHint::None),
            end_label,
            object,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        );
        // Check if value is integral.
        let int_value = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .truncate_float64_to_int32_overflow_undefined_2(ConstOrV::from_v(float_value));
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .float64_equal(
                    ConstOrV::from_v(float_value),
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .change_int32_to_float64(ConstOrV::from_v(int_value))
                    )
                ),
                BranchHint::None
            ),
            int_to_smi_label,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        );
        goto!(self, end_label, object, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .control_flow_helper_bind_label(int_to_smi_label, SourceLocation::current_if_debug())
            .parts();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .control_flow_helper_goto(
                end_label,
                Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, Smi>(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .tag_smi(<ConstOrV<Word32, u32>>::from_v(int_value)),
                )),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .control_flow_helper_bind_label(custom_map_wrapper_label, SourceLocation::current_if_debug())
            .parts();
        let custom_map = V::<WasmCustomMap>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .load(
                object.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMapWrapper, wrapped) as i32,
            ),
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .control_flow_helper_goto(
                end_label,
                Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, WasmCustomMap>(custom_map)),
            );
        let result = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .control_flow_helper_bind(end_label, SourceLocation::current_if_debug())
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_extern_convert_any(&self, object: V<Object>, is_nullable: bool) -> V<Object> {
        rt::object!(
            end = Label::<LabelBase<false, Object>>::construct_assembler_ptr_2(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if is_nullable {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerMachineOptimizationReducer);
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .control_flow_helper_bind_if(
                ConditionWithHint::new(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    ))
                    .is_null(object, WASM_ANY_REF.to_value_type()),
                    BranchHint::None,
                ),
                state.p(),
            ) {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .control_flow_helper_goto(
                    end,
                    Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, HeapObject>(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .null(WASM_EXTERN_REF.to_value_type()),
                    )),
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        // TODO(jkummerow): Would be nice if we had type information to decide
        // which checks are necessary.
        // Perhaps move this lowering to the WasmGCTypedOptimizationReducer?
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .is_smi(object),
                BranchHint::None
            ),
            end,
            object,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        );
        let maybe_shared = SharedFlag::new(V8_FLAGS.wasm_shared.to_value());
        goto_if_not_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .has_instance_type(object, instance_types::WASM_CUSTOM_MAP_TYPE, maybe_shared),
                BranchHint::None
            ),
            end,
            object,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        );
        // For WasmCustomMaps, fetch or allocate their JS wrapper.
        let maybe_wrapper = V::<Object>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .load(
                object.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMap, js_wrapper) as i32,
            ),
        );
        goto_if_not_3!(
            self,
            ConditionWithHint::new(
                (*rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                ))
                .is_null(maybe_wrapper, WASM_EXTERN_REF.to_value_type()),
                BranchHint::False
            ),
            end,
            maybe_wrapper,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        );
        let wrapper: V<JSObject> = if matches!(self.asm().data().pipeline_kind(), TurboshaftPipelineKind::Wasm) {
            V::<JSObject>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .wasm_call_runtime(
                    self.asm().phase_zone(),
                    FunctionId::WasmExternConvertAny,
                    initializer_list::of(&[object.base]),
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .no_context_constant(),
                    CanThrow::new(true),
                ),
            )
        } else {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .call_runtime::<WasmExternConvertAny, _, JSObject, 0, false, ()>(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .no_context_constant(),
                Ptr::to(&mut WasmExternConvertAnyArguments { object }),
            )
        };
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .control_flow_helper_goto(end, Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, JSObject>(wrapper)));
        let result = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .control_flow_helper_bind(end, SourceLocation::current_if_debug())
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_annotation(&self, value: V<Object>, type_: ValueType) -> V<Object> {
        // Remove type annotation operations as they are not needed any more.
        value
    }

    #[inline]
    pub unsafe fn reduce_struct_get(
        &self,
        object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        frame_state: OptionalV<EagerFrameState>,
        type_: Ptr<StructType>,
        type_index: ModuleTypeIndex,
        field_index: i32,
        is_signed: bool,
        null_check: CheckForNull,
        memory_order: optional_2<u8>,
    ) -> V<Any> {
        let pair { first: explicit_null_check, second: implicit_null_check } =
            self.null_checks_for_struct_op(null_check, field_index);
        if explicit_null_check {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .trap_if_eager_frame_state(
                ConstOrV::from_v(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    ))
                    .is_null(V::from_v_wasm_struct_union(object), WASM_ANY_REF.to_value_type()),
                ),
                frame_state,
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let mut load_kind: LoadOpKind =
            if implicit_null_check { LoadOpKind::trap_on_null() } else { LoadOpKind::tagged_base() };
        if *type_.is_shared().to_ref() {
            load_kind = load_kind.shared_base();
        }
        if field_index == StructGetOp::DESC_FIELD_INDEX {
            // Can't use {load_map_field} because that doesn't support specifying
            // {LoadOp::Kind::trap_on_null}.
            let map = V::<Map>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .load(
                    object.base,
                    load_kind.immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    offset_of!(HeapObject, map) as i32,
                ),
            );
            if *type_.is_shared().to_ref() {
                unimplemented!();
            }
            if V8_FLAGS.wasm_merged_descriptors.to_value() {
                return V::from_v_map(map);
            }
            return V::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .load(
                    map.base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    offset_of!(Map, instance_descriptors) as i32,
                ),
            );
        }
        if !type_.mutability(field_index as u32) {
            load_kind = load_kind.immutable();
        }
        if memory_order.has_value() {
            // TODO(mliedtke): Support acquire release semantics if specified as the
            // memory order.
            load_kind = load_kind.atomic();
        }
        let repr = self.representation_for(type_.field(field_index as u32), is_signed);
        V::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .load(object.base, load_kind, repr, WasmStruct::field_offset(type_, field_index)),
        )
    }

    #[inline]
    pub unsafe fn reduce_struct_set(
        &self,
        object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        value: V<Any>,
        frame_state: OptionalV<EagerFrameState>,
        type_: Ptr<StructType>,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        mut memory_order: optional_2<u8>,
        write_barrier: WriteBarrierKind,
        kind: StructSetOpKind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if eq_value_value(memory_order.p(), Ptr::to(&mut atomic_memory_order::ACQ_REL)) {
            memory_order = optional_2::from_value(atomic_memory_order::SEQ_CST);
        }
        let pair { first: explicit_null_check, second: implicit_null_check } =
            self.null_checks_for_struct_op(null_check, field_index);
        if explicit_null_check {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .trap_if_eager_frame_state(
                ConstOrV::from_v(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    ))
                    .is_null(V::from_v_wasm_struct_union(object), WASM_ANY_REF.to_value_type()),
                ),
                frame_state,
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let mut store_kind: LoadOpKind =
            if implicit_null_check { LoadOpKind::trap_on_null() } else { LoadOpKind::tagged_base() };
        if memory_order.has_value() {
            store_kind = store_kind.atomic();
        }
        let repr = self.representation_for(type_.field(field_index as u32), true);
        // TODO(jkummerow): Be smarter when selecting the WriteBarrierKind:
        //  - if {value} is always an i31: NoWriteBarrier
        //  - if {value} is never an i31: PointerWriteBarrier
        // And apply the same logic to array_set.
        // DCHECK_IMPLIES(write_barrier == FullWriteBarrier, type->field(field_index).is_ref());
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .store_atomic_memory_order(
                object.base,
                value.base,
                store_kind,
                repr,
                write_barrier,
                memory_order,
                WasmStruct::field_offset(type_, field_index),
                0,
                matches!(kind, StructSetOpKind::Initialize),
                TRUSTED_POINTER_NULL_TAG,
            );
        V::from_op_index(OpIndex::invalid())
    }

    #[inline]
    pub unsafe fn reduce_struct_atomic_rmw(
        &self,
        object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOpBinOp,
        type_: Ptr<StructType>,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        memory_order: AtomicMemoryOrder,
    ) -> V<Word> {
        let pair { first: explicit_null_check, second: implicit_null_check } =
            self.null_checks_for_struct_op(null_check, field_index);
        if explicit_null_check {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .trap_if(
                ConstOrV::from_v(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    ))
                    .is_null(V::from_v_wasm_struct_union(object), WASM_ANY_REF.to_value_type()),
                ),
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let repr = self.representation_for(type_.field(field_index as u32), false);
        let offset = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .word_ptr_constant(WasmStruct::field_offset(type_, field_index).wrapping_sub(HEAP_OBJECT_TAG) as usize);
        let kind: MemoryAccessKind =
            if implicit_null_check { MemoryAccessKind::Trapping } else { MemoryAccessKind::Normal };
        if matches!(bin_op, AtomicRMWOpBinOp::CompareExchange) {
            V::<Word>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .atomic_compare_exchange(
                    V::from_v_wasm_struct_union(object),
                    offset,
                    expected.value(),
                    value,
                    repr.to_register_representation(),
                    repr,
                    kind,
                    RegisterRepresentation::tagged(),
                ),
            )
        } else {
            V::<Word>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .atomic_rmw(
                    V::from_v_wasm_struct_union(object),
                    offset,
                    value,
                    bin_op,
                    repr.to_register_representation(),
                    repr,
                    kind,
                    RegisterRepresentation::tagged(),
                ),
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_array_get(
        &self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        array_type: Ptr<ArrayType>,
        is_signed: bool,
        memory_order: optional_2<u8>,
        shared_base: SharedFlag,
    ) -> V<Any> {
        let is_mutable = array_type.mutability();
        let mut load_kind = LoadOpKind::tagged_base();
        if !is_mutable {
            load_kind = load_kind.immutable();
        }
        if memory_order.has_value() {
            load_kind = load_kind.atomic();
        }
        if *shared_base.to_ref() {
            load_kind = load_kind.shared_base();
        }
        V::from_op_index(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer).load_optional_op_index(array.base, OptionalOpIndex::from_op_index(self.array_index_to_int_ptr::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(index).base), load_kind, self.representation_for(array_type.element_type(), is_signed), WasmArray::header_size_with_is_shared(array_type.is_shared()), array_type.element_type().value_kind_size_log2()))
    }

    #[inline]
    pub unsafe fn reduce_array_set(
        &self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        value: V<Any>,
        element_type: ValueType,
        is_shared: SharedFlag,
        mut memory_order: optional_2<u8>,
        write_barrier: WriteBarrierKind,
        kind: ArraySetOpKind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if eq_value_value(memory_order.p(), Ptr::to(&mut atomic_memory_order::ACQ_REL)) {
            memory_order = optional_2::from_value(atomic_memory_order::SEQ_CST);
        }
        let mut store_kind = LoadOpKind::tagged_base();
        if memory_order.has_value() {
            store_kind = store_kind.atomic();
        }
        // DCHECK_IMPLIES(write_barrier == FullWriteBarrier, element_type.is_ref());
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer).store_optional_op_index_atomic_memory_order(array.base, OptionalOpIndex::from_op_index(self.array_index_to_int_ptr::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(index).base), value.base, store_kind, self.representation_for(element_type, true), write_barrier, memory_order, WasmArray::header_size_with_is_shared(is_shared), element_type.value_kind_size_log2(), matches!(kind, ArraySetOpKind::Initialize), TRUSTED_POINTER_NULL_TAG);
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_array_atomic_rmw(
        &self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOpBinOp,
        element_type: ValueType,
        is_shared: SharedFlag,
        memory_order: AtomicMemoryOrder,
    ) -> OpIndex {
        let repr = self.representation_for(element_type, false);
        let index_scaled = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer).word_ptr_shift_left(ConstOrV::from_v(self.array_index_to_int_ptr::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(index)), <ConstOrV<Word32, u32>>::new(element_type.value_kind_size_log2() as u32));
        let offset = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .word_ptr_add(
            ConstOrV::from_v(index_scaled),
            ConstOrV::<Word64, usize, optional_2<usize>>::new(
                WasmArray::header_size_with_is_shared(is_shared).wrapping_sub(HEAP_OBJECT_TAG) as usize,
            ),
        );
        if matches!(bin_op, AtomicRMWOpBinOp::CompareExchange) {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .atomic_compare_exchange(
                V::from_v_wasm_array_union(array),
                offset,
                expected.value(),
                value,
                repr.to_register_representation(),
                repr,
                MemoryAccessKind::Normal,
                RegisterRepresentation::tagged(),
            )
        } else {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .atomic_rmw(
                V::from_v_wasm_array_union(array),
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
        &self,
        array: V<Union<WasmArray, WasmNull>>,
        frame_state: OptionalV<EagerFrameState>,
        null_check: CheckForNull,
        shared_base: SharedFlag,
    ) -> V<Word32> {
        let explicit_null_check = matches!(null_check, CheckForNull::WithNullCheck)
            && matches!(self.null_check_strategy, NullCheckStrategy::Explicit);
        let implicit_null_check = matches!(null_check, CheckForNull::WithNullCheck)
            && matches!(self.null_check_strategy, NullCheckStrategy::TrapHandler);
        if explicit_null_check {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .trap_if_eager_frame_state(
                ConstOrV::from_v(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    ))
                    .is_null(V::from_v_wasm_array_union(array), WASM_ANY_REF.to_value_type()),
                ),
                frame_state,
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let mut load_kind: LoadOpKind = if implicit_null_check {
            LoadOpKind::trap_on_null().immutable()
        } else {
            LoadOpKind::tagged_base().immutable()
        };
        if *shared_base.to_ref() {
            load_kind = load_kind.shared_base();
        }
        V::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .load(
                array.base,
                load_kind,
                self.representation_for(WASM_I32.to_value_type(), true),
                offset_of!(WasmArray, length) as i32,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_array(
        &self,
        rtt: V<Map>,
        length: V<Word32>,
        array_type: Ptr<ArrayType>,
    ) -> V<WasmArray> {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .trap_if_not(
                ConstOrV::from_v(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .uint32_less_than_or_equal(
                        ConstOrV::from_v(length),
                        <ConstOrV<Word32, u32>>::new(WasmArray::max_length(array_type) as u32),
                    ),
                ),
                trap_id::TRAP_ARRAY_TOO_LARGE,
            );
        let element_type = array_type.element_type();
        let is_shared = array_type.is_shared();
        // round_up(length * value_size, OBJECT_ALIGNMENT) =
        //   RoundDown(length * value_size + OBJECT_ALIGNMENT - 1,
        //             OBJECT_ALIGNMENT);
        let padded_length = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .word32_bitwise_and(
            ConstOrV::from_v(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .word32_add(
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .word32_mul(
                            ConstOrV::from_v(length),
                            <ConstOrV<Word32, u32>>::new(element_type.value_kind_size() as u32),
                        ),
                    ),
                    <ConstOrV<Word32, u32>>::new((OBJECT_ALIGNMENT - 1) as u32),
                ),
            ),
            <ConstOrV<Word32, u32>>::new(-OBJECT_ALIGNMENT as u32),
        );
        let mut a = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .allocate::<WasmArray>(
            ConstOrV::from_v(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .change_uint32_to_uint_ptr(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word32_add(
                        ConstOrV::from_v(padded_length),
                        <ConstOrV<Word32, u32>>::new(WasmArray::header_size_with_is_shared(is_shared) as u32),
                    ),
                ),
            ),
            if *is_shared.to_ref() { AllocationType::SharedOld } else { AllocationType::Young },
            if *is_shared.to_ref() { AllocationAlignment::DoubleAligned } else { AllocationAlignment::TaggedAligned },
        );
        // TODO(14108): The map and empty fixed array initialization should be an
        // immutable store.
        // not used for stores
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .initialize_field_field_access(
                a.p(),
                Ptr::to(&mut AccessBuilder::for_map(
                    if *is_shared.to_ref() {
                        WriteBarrierKind::MapWriteBarrier
                    } else {
                        WriteBarrierKind::NoWriteBarrier
                    },
                    is_shared,
                )),
                V::from_v_map(rtt),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .initialize_field_field_access(
                a.p(),
                Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash()),
                V::from_v_heap_object(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .root_constant_with_index(RootIndex::EmptyFixedArray),
                ),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .initialize_field_field_access(
                a.p(),
                Ptr::to(&mut AccessBuilder::for_wasm_array_length()),
                V::from_v_word32_word_with_bits(length),
            );
        // Note: Only the array header initialization is finished here, the elements
        // still need to be initialized by other code.
        let array = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .finish_initialization(a.p());
        array
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_struct(
        &self,
        rtt: V<Map>,
        struct_type: Ptr<StructType>,
        type_index: ModuleTypeIndex,
    ) -> V<WasmStruct> {
        // Only the WasmAllocateDescriptorStruct builtin can allocate descriptors.
        // DCHECK(!struct_type->is_descriptor());
        let size = WasmStruct::size(struct_type);
        let mut s = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .allocate::<WasmStruct>(
            ConstOrV::<Word64, usize, optional_2<usize>>::new(size as usize),
            if *struct_type.is_shared().to_ref() { AllocationType::SharedOld } else { AllocationType::Young },
            if *struct_type.is_shared().to_ref() {
                AllocationAlignment::DoubleAligned
            } else {
                AllocationAlignment::TaggedAligned
            },
        );
        // Objects allocated into old-space need a write barrier for initialization.
        // not used for stores
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .initialize_field_field_access(
                s.p(),
                Ptr::to(&mut AccessBuilder::for_map(
                    if *struct_type.is_shared().to_ref() {
                        WriteBarrierKind::MapWriteBarrier
                    } else {
                        WriteBarrierKind::NoWriteBarrier
                    },
                    struct_type.is_shared(),
                )),
                V::from_v_map(rtt),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .initialize_field_field_access(
                s.p(),
                Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash()),
                V::from_v_heap_object(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .root_constant_with_index(RootIndex::EmptyFixedArray),
                ),
            );
        // Note: Struct initialization isn't finished here, the user defined fields
        // still need to be initialized by other operations.
        let struct_value = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .finish_initialization(s.p());
        struct_value
    }

    #[inline]
    pub unsafe fn reduce_wasm_ref_func(
        &self,
        wasm_instance: V<WasmTrustedInstanceData>,
        function_index: u32,
    ) -> V<WasmFuncRef> {
        let func_refs = load_immutable_instance_field!(
            self,
            wasm_instance.base,
            MemoryRepresentation::tagged_pointer(),
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        );
        let maybe_func_ref = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .load_fixed_array_element(func_refs, function_index as i32);
        rt::object!(
            done = Label::<LabelBase<false, WasmFuncRef>>::construct_assembler_ptr_2(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerMachineOptimizationReducer);
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .control_flow_helper_bind_if(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .is_smi(maybe_func_ref),
                    BranchHint::False,
                ),
                state.p(),
            ) {
                let from_builtin = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .call_wasm_builtin(Ptr::to(&mut WasmRefFuncArguments {
                    wasm_instance,
                    function_index: rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word32_constant(function_index),
                }));
                goto!(self, done, from_builtin, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer);
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .control_flow_helper_bind_else(state.p())
            {
                goto!(
                    self,
                    done,
                    V::<WasmFuncRef>::cast(maybe_func_ref),
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        let result_value = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
        .parts()
        .1;
        result_value
    }

    #[inline]
    pub unsafe fn reduce_string_as_wtf16(&self, string: V<String>) -> V<String> {
        rt::object!(
            done = Label::<LabelBase<false, String>>::construct_assembler_ptr_2(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let instance_type = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .load_instance_type_field(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .load_map_field(V::from_v_string(string), SharedFlag::new(false)),
        );
        let string_representation = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .word32_bitwise_and(ConstOrV::from_v(instance_type), <ConstOrV<Word32, u32>>::new(STRING_REPRESENTATION_MASK));
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .word32_equal(ConstOrV::from_v(string_representation), <ConstOrV<Word32, u32>>::new(kSeqStringTag)),
                BranchHint::None
            ),
            done,
            string,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        );
        goto!(
            self,
            done,
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .wasm_call_builtin_through_jumptable(Ptr::to(&mut TupleV::from_value(string))),
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        );
        let result = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_string_prepare_for_get_code_unit(&self, original_string: V<Object>) -> OpIndex {
        // string
        // instance type
        // offset
        rt::object!(dispatch = LoopLabelObject::construct_object(self.asm(), SourceLocation::current_if_debug()));
        // string
        // instance type
        // offset
        rt::object!(
            direct_string = Label::<LabelBaseObject<false, Word32>>::construct(
                self.asm(),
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
            done = Label::<LabelBaseObject<false, Word64>>::construct(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let original_type = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .load_instance_type_field(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .load_map_field(original_string, SharedFlag::new(false)),
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer).control_flow_helper_goto_2::<_, _, _, Ptr<TupleObjectWord32ConstOrV>, TupleObjectWord32V, TupleObjectWord32ConstOrV, List1ReducerBase>(dispatch, Ptr::to(&mut TupleObjectWord32ConstOrV::with_3_values_0_word32(original_string, original_type, 0)));
        let (run_loop_672, string, instance_type, offset) = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .control_flow_helper_bind_loop::<_, _, _, TupleBoolObjectWord32>(dispatch, SourceLocation::current_if_debug())
        .parts();
        if run_loop_672 {
            {
                rt::object!(
                    thin_string = Label::<LabelBase_2<false>>::construct_assembler_ptr_2(
                        self.asm(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                rt::object!(
                    cons_string = Label::<LabelBase_2<false>>::construct_assembler_ptr_2(
                        self.asm(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .control_flow_helper_goto_if_object(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .word32_equal(
                            ConstOrV::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                )
                                .word32_bitwise_and(
                                    ConstOrV::from_v(instance_type),
                                    <ConstOrV<Word32, u32>>::new(IS_INDIRECT_STRING_MASK),
                                ),
                            ),
                            <ConstOrV<Word32, u32>>::new(IS_DIRECT_STRING_TAG as u32),
                        ),
                        BranchHint::None,
                    ),
                    direct_string,
                    Ptr::to(&mut TupleObjectWord32ConstOrV::with_3_values_0_object(string, instance_type, offset)),
                );
                // Handle indirect strings.
                let string_representation = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .word32_bitwise_and(
                    ConstOrV::from_v(instance_type),
                    <ConstOrV<Word32, u32>>::new(STRING_REPRESENTATION_MASK),
                );
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .word32_equal(
                            ConstOrV::from_v(string_representation),
                            <ConstOrV<Word32, u32>>::new(kThinStringTag)
                        ),
                        BranchHint::None
                    ),
                    thin_string,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                );
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .word32_equal(
                            ConstOrV::from_v(string_representation),
                            <ConstOrV<Word32, u32>>::new(kConsStringTag)
                        ),
                        BranchHint::None
                    ),
                    cons_string,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                );
                // Sliced string.
                let new_offset = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .word32_add(
                    ConstOrV::from_v(offset),
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .untag_smi(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                            )
                            .load_field::<Smi>(string, Ptr::to(&mut AccessBuilder::for_sliced_string_offset())),
                        ),
                    ),
                );
                let parent = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .load_field::<Object>(string, Ptr::to(&mut AccessBuilder::for_sliced_string_parent()));
                let parent_type = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .load_instance_type_field(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .load_map_field(parent, SharedFlag::new(false)),
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer).control_flow_helper_goto_2::<_, _, _, Ptr<TupleObjectWord32ConstOrV>, TupleObjectWord32V, TupleObjectWord32ConstOrV, List1ReducerBase>(dispatch, Ptr::to(&mut TupleObjectWord32ConstOrV::with_3_values_0_object(parent, parent_type, new_offset)));
                // Thin string.
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .control_flow_helper_bind_label(thin_string, SourceLocation::current_if_debug())
                .parts();
                let actual = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .load_field::<Object>(string, Ptr::to(&mut AccessBuilder::for_thin_string_actual()));
                let actual_type = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .load_instance_type_field(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .load_map_field(actual, SharedFlag::new(false)),
                );
                // ThinStrings always reference (internalized) direct strings.
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .control_flow_helper_goto_object(
                    direct_string,
                    Ptr::to(&mut TupleObjectWord32ConstOrV::with_3_values_0_object(actual, actual_type, offset)),
                );
                // Flat cons string. (Non-flat cons strings are ruled out by
                // string.as_wtf16.)
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .control_flow_helper_bind_label(cons_string, SourceLocation::current_if_debug())
                .parts();
                let first = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .load_field::<Object>(string, Ptr::to(&mut AccessBuilder::for_cons_string_first()));
                let first_type = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .load_instance_type_field(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .load_map_field(first, SharedFlag::new(false)),
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer).control_flow_helper_goto_2::<_, _, _, Ptr<TupleObjectWord32ConstOrV>, TupleObjectWord32V, TupleObjectWord32ConstOrV, List1ReducerBase>(dispatch, Ptr::to(&mut TupleObjectWord32ConstOrV::with_3_values_0_object(first, first_type, offset)));
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .control_flow_helper_end_loop(dispatch);
        }
        {
            let (_, string, instance_type, offset) = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .control_flow_helper_bind_object(direct_string, SourceLocation::current_if_debug())
            .parts();
            let is_onebyte = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .word32_bitwise_and(ConstOrV::from_v(instance_type), <ConstOrV<Word32, u32>>::new(STRING_ENCODING_MASK));
            // Char width shift is 1 - (is_onebyte).
            let charwidth_shift = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .word32_sub(
                <ConstOrV<Word32, u32>>::new(1),
                ConstOrV::from_v(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word32_shift_right_logical(ConstOrV::from_v(is_onebyte), <ConstOrV<Word32, u32>>::new(3)),
                ),
            );
            rt::object!(
                external = Label::<LabelBase_2<false>>::construct_assembler_ptr_2(
                    self.asm(),
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            let string_representation = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .word32_bitwise_and(
                ConstOrV::from_v(instance_type),
                <ConstOrV<Word32, u32>>::new(STRING_REPRESENTATION_MASK),
            );
            goto_if!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word32_equal(
                        ConstOrV::from_v(string_representation),
                        <ConstOrV<Word32, u32>>::new(kExternalStringTag)
                    ),
                    BranchHint::None
                ),
                external,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            );
            // Sequential string.
            // DCHECK_EQ(AccessBuilder::for_seq_one_byte_string_character().header_size,
            //     AccessBuilder::for_seq_two_byte_string_character().header_size);
            let chars_start_offset = AccessBuilder::for_seq_one_byte_string_character().header_size;
            let final_offset = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .word32_add(
                <ConstOrV<Word32, u32>>::new(chars_start_offset.wrapping_sub(HEAP_OBJECT_TAG) as u32),
                ConstOrV::from_v(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word32_shift_left(ConstOrV::from_v(offset), ConstOrV::from_v(charwidth_shift)),
                ),
            );
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .control_flow_helper_goto_object::<_, usize>(
                done,
                Ptr::to(&mut {
                    let a = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .change_int32_to_int_ptr(<ConstOrV<Word32, u32>>::from_v(final_offset));
                    TupleObjectWord64ConstOrV::with_3_values_0_object(string, a, charwidth_shift)
                }),
            );
            // External string.
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .control_flow_helper_bind_label(external, SourceLocation::current_if_debug())
            .parts();
            // offset
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .control_flow_helper_goto_if_object(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word32_bitwise_and(
                        ConstOrV::from_v(instance_type),
                        <ConstOrV<Word32, u32>>::new(UNCACHED_EXTERNAL_STRING_MASK),
                    ),
                    BranchHint::None,
                ),
                done,
                Ptr::to(&mut TupleObjectWord64ConstOrV::with_3_values_0_word64_object(
                    string,
                    0,
                    CHAR_WIDTH_BAILOUT_SENTINEL,
                )),
            );
            let field_access = AccessBuilder::for_external_string_resource_data();
            let resource = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .load_external_pointer_from_object(
                string,
                field_access.offset,
                field_access.external_pointer_tag,
            );
            let shifted_offset = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .word32_shift_left(ConstOrV::from_v(offset), ConstOrV::from_v(charwidth_shift));
            let final_offset_external = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .word_ptr_add(
                ConstOrV::from_v(resource),
                ConstOrV::from_v(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .change_int32_to_int_ptr(ConstOrV::from_v(shifted_offset)),
                ),
            );
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .control_flow_helper_goto_object(
                done,
                Ptr::to(&mut TupleObjectWord64ConstOrV::with_3_values_0_word64_smi(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .smi_constant(Smi::from_int(0)),
                    final_offset_external,
                    charwidth_shift,
                )),
            );
        }
        let (_, base, final_offset, charwidth_shift) = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .control_flow_helper_bind_object(done, SourceLocation::current_if_debug())
        .parts();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .make_tuple_initializer_list(initializer_list::of(&[
                V::<Any>::from_v_object(base),
                V::<Any>::from_v_word64_word_with_bits(final_offset),
                V::<Any>::from_v_word32_word_with_bits(charwidth_shift),
            ]))
            .base
    }

    #[inline]
    pub unsafe fn should_lower_into_branch(&self, ig_index: OpIndex, check: Ptr<WasmTypeCheckOp>) -> bool {
        if !check.rtt().has_value() || !check.saturated_use_count.is(1) {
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
        let block = rt::base_after!(
            self.asm(),
            AssemblerData,
            GraphVisitor<
                WasmLoweringReducer<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                >,
            >
        )
        .current_input_block();
        if !block.contains(ig_index) {
            return false;
        }
        let branch = block
            .last_operation(self.asm().input_graph())
            .try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>();
        !branch.is_null() && branch.condition().eq(ig_index)
    }
}

impl WasmLoweringReducer<StringEscapeAnalysisReducer> {
    #[inline]
    pub unsafe fn construct(&self) {
        StringEscapeAnalysisReducer::construct(self);
        self.m().module = self.asm().data().wasm_module();
        self.m().null_check_strategy = if is_trap_handler_enabled() && self.asm().data().is_wasm() {
            NullCheckStrategy::TrapHandler
        } else {
            NullCheckStrategy::Explicit
        };
    }

    #[inline]
    pub unsafe fn destroy(&self) { StringEscapeAnalysisReducer::destroy(self); }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn reduce_global_get(&self, instance: V<WasmTrustedInstanceData>, global: Ptr<WasmGlobal>) -> V<Any> {
        V::from_op_index(self.lower_global_set_or_get::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(instance, V::from_op_index(OpIndex::invalid()), global, WasmLoweringReducerGlobalMode::Load))
    }

    #[inline]
    pub unsafe fn reduce_global_set(
        &self,
        instance: V<WasmTrustedInstanceData>,
        value: V<Any>,
        global: Ptr<WasmGlobal>,
    ) -> OpIndex {
        self.lower_global_set_or_get::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(instance, value, global, WasmLoweringReducerGlobalMode::Store)
    }

    #[inline]
    // DCHECK(RootsTable::is_immortal_immovable(index));
    pub unsafe fn reduce_root_constant(&self, index: RootIndex) -> OpIndex {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .load(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .load_root_register(),
                LoadOpKind::raw_aligned().immutable(),
                MemoryRepresentation::any_uncompressed_tagged(),
                IsolateData::root_slot_offset(index),
            )
    }

    #[inline]
    pub unsafe fn reduce_is_root_constant(&self, object: OpIndex, index: RootIndex) -> V<Word32> {
        if RootsTable::is_read_only(index) {
            let root = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .bitcast_word_ptr_to_tagged::<Object>(ConstOrV::from_v(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .uint_ptr_constant(crate::static_roots::AddressOf(index) as usize),
            ));
            return rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .tagged_equal(V::from_op_index(object), V::from_v_object(root));
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .tagged_equal(
                V::from_op_index(object),
                V::from_v_heap_object(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .root_constant_with_index(index),
                ),
            )
    }

    #[inline]
    pub unsafe fn reduce_null(&self, type_: ValueType) -> OpIndex {
        let index: RootIndex = if type_.use_wasm_null() { RootIndex::WasmNull } else { RootIndex::NullValue };
        self.reduce_root_constant(index)
    }

    #[inline]
    pub unsafe fn reduce_is_null(&self, object: OpIndex, type_: ValueType) -> V<Word32> {
        let index: RootIndex = if type_.use_wasm_null() { RootIndex::WasmNull } else { RootIndex::NullValue };
        self.reduce_is_root_constant(object, index)
    }

    #[inline]
    pub unsafe fn reduce_assert_not_null(
        &self,
        object: V<Object>,
        frame_state: OptionalV<EagerFrameState>,
        type_: ValueType,
        trap_id: TrapId,
    ) -> V<Object> {
        if trap_id == trap_id::TRAP_NULL_DEREFERENCE {
            if V8_FLAGS.wasm_skip_null_checks.to_value() {
                return object;
            }
            // Use an explicit null check if
            // (1) we cannot use trap handler or
            // (2) the object might be a Smi (anyref, externref, exnref) or
            // (3) null checks for the object's type must check for JS null.
            let use_explicit_check = matches!(self.null_check_strategy, NullCheckStrategy::Explicit)
                || type_.can_be_i31()
                || is_subtype_of_value_type(
                    WASM_EXN_REF.as_non_null().to_value_type(),
                    type_.as_non_shared(),
                    self.module,
                )
                || !type_.use_wasm_null();
            if !use_explicit_check {
                let mut load_kind = LoadOpKind::trap_on_null();
                if *type_.is_shared().to_ref() {
                    load_kind = load_kind.shared_base();
                }
                if !V8_FLAGS.wasm_stringref.to_value()
                    || !is_subtype_of_value_type(
                        WASM_STRING_REF.as_non_null().to_value_type(),
                        type_.as_non_shared(),
                        self.module,
                    )
                {
                    load_kind = load_kind.immutable();
                }
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .load(
                    object.base,
                    load_kind,
                    MemoryRepresentation::tagged_pointer(),
                    offset_of!(HeapObject, map) as i32,
                );
                return object;
            }
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .trap_if_eager_frame_state(
                ConstOrV::from_v(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    ))
                    .is_null(object, type_),
                ),
                frame_state,
                trap_id,
            );
        object
    }

    #[inline]
    pub unsafe fn reduce_rtt_canon(&self, rtts: V<FixedArray>, type_index: ModuleTypeIndex) -> V<Map> {
        let map_offset = FixedArray::offset_of_data_start_fixed_array()
            .wrapping_add((type_index.index as i32).wrapping_mul(TAGGED_SIZE));
        V::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .load(
                rtts.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::any_tagged(),
                map_offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check(
        &self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<Word32> {
        if rtt.has_value() {
            self.reduce_wasm_type_check_rtt::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(object, rtt, config)
        } else {
            self.reduce_wasm_type_check_abstract::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(object, config)
        }
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_check(
        &self,
        ig_index: V<Word32>,
        check: Ptr<WasmTypeCheckOp>,
    ) -> V<Word32> {
        if self.should_lower_into_branch(ig_index.base, check) {
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph_wasm_type_check_wasm_type_check_op_2::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
            StringEscapeAnalysisReducer,
        >(self, ig_index.base, check))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(&self, ig_index: V<None_>, branch: Ptr<BranchOp>) -> V<None_> {
        let check = self
            .asm()
            .input_graph()
            .get(branch.condition().base)
            .try_cast::<WasmTypeCheckOp, { OperationT::<WasmTypeCheckOp>::OPCODE as u8 }>();
        if check.is_null() || !self.should_lower_into_branch(branch.condition().base, check) {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::reduce_input_graph_branch::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
                WasmLoweringReducer<StringEscapeAnalysisReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
            >(self, ig_index.base, branch));
        }
        // The type check was skipped when visiting it.
        // DCHECK(!__ template MapToNewGraph<true>(branch.condition()).valid());
        self.branch_on_wasm_type_check_rtt::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>).map_to_new_graph_v::<false, _, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(check.object(), -1), rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>).map_to_new_graph_v::<false, _, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(check.rtt().value(), -1), check.config, rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>).map_to_new_graph(branch.if_true), rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>).map_to_new_graph(branch.if_false), branch.hint);
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast(
        &self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        if rtt.has_value() {
            self.reduce_wasm_type_cast_rtt::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(object, rtt, frame_state, config)
        } else {
            self.reduce_wasm_type_cast_abstract::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(object, frame_state, config)
        }
    }

    #[inline]
    pub unsafe fn reduce_any_convert_extern(
        &self,
        object: V<Object>,
        is_shared: SharedFlag,
        is_nullable: bool,
    ) -> V<Object> {
        rt::object!(
            end_label = Label::<LabelBase<false, Object>>::construct_assembler_ptr_3(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            null_label = Label::<LabelBase_2<false>>::construct_assembler_ptr_3(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            smi_label = Label::<LabelBase_2<false>>::construct_assembler_ptr_3(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            int_to_smi_label = Label::<LabelBase_2<false>>::construct_assembler_ptr_3(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            heap_number_label = Label::<LabelBase_2<false>>::construct_assembler_ptr_3(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            custom_map_wrapper_label = Label::<LabelBase_2<false>>::construct_assembler_ptr_3(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if is_nullable {
            goto_if!(
                self,
                ConditionWithHint::new(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    ))
                    .is_null(object, WASM_EXTERN_REF.to_value_type()),
                    BranchHint::None
                ),
                null_label,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            );
        }
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .is_smi(object),
                BranchHint::None
            ),
            smi_label,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        );
        // We don't need to mark the object as potentially-shared because we put
        // TSan annotations on the any->extern conversion.
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .has_instance_type(object, instance_types::HEAP_NUMBER_TYPE, SharedFlag::new(false)),
                BranchHint::None
            ),
            heap_number_label,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        );
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .has_instance_type(
                    object,
                    instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
                    SharedFlag::new(false)
                ),
                BranchHint::None
            ),
            custom_map_wrapper_label,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        );
        // For anything else, just pass through the value.
        goto!(self, end_label, object, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer);
        if is_nullable {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_bind_label(null_label, SourceLocation::current_if_debug())
            .parts();
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_goto(
                end_label,
                Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, HeapObject>(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .null(WASM_ANY_REF.to_value_type()),
                )),
            );
        }
        // Canonicalize SMI.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .control_flow_helper_bind_label(smi_label, SourceLocation::current_if_debug())
            .parts();
        goto!(self, end_label, object, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer);
        // Convert HeapNumber to SMI if possible.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .control_flow_helper_bind_label(heap_number_label, SourceLocation::current_if_debug())
            .parts();
        let float_value = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .load_heap_number_value(V::cast(object));
        // Check range of float value.
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .float64_less_than(
                    ConstOrV::from_v(float_value),
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                        )
                        .float64_constant_f64(INT31_MIN_VALUE as f64)
                    )
                ),
                BranchHint::None
            ),
            end_label,
            object,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        );
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .float64_less_than(
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                        )
                        .float64_constant_f64(INT31_MAX_VALUE as f64)
                    ),
                    ConstOrV::from_v(float_value)
                ),
                BranchHint::None
            ),
            end_label,
            object,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        );
        // Check if value is -0.
        let float_bits = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .bitcast_float64_to_word64(ConstOrV::from_v(float_value));
        let is_minus_zero = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .word64_equal(
            ConstOrV::from_v(float_bits),
            ConstOrV::<Word64, usize, optional_2<usize>>::new(MINUS_ZERO_BITS as usize),
        );
        goto_if_3!(
            self,
            ConditionWithHint::new(is_minus_zero, BranchHint::None),
            end_label,
            object,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        );
        // Check if value is integral.
        let int_value = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .truncate_float64_to_int32_overflow_undefined_2(ConstOrV::from_v(float_value));
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .float64_equal(
                    ConstOrV::from_v(float_value),
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                        )
                        .change_int32_to_float64(ConstOrV::from_v(int_value))
                    )
                ),
                BranchHint::None
            ),
            int_to_smi_label,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        );
        goto!(self, end_label, object, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .control_flow_helper_bind_label(int_to_smi_label, SourceLocation::current_if_debug())
            .parts();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .control_flow_helper_goto(
                end_label,
                Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, Smi>(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .tag_smi(<ConstOrV<Word32, u32>>::from_v(int_value)),
                )),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .control_flow_helper_bind_label(custom_map_wrapper_label, SourceLocation::current_if_debug())
            .parts();
        let custom_map = V::<WasmCustomMap>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .load(
                object.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMapWrapper, wrapped) as i32,
            ),
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .control_flow_helper_goto(
                end_label,
                Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, WasmCustomMap>(custom_map)),
            );
        let result = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .control_flow_helper_bind(end_label, SourceLocation::current_if_debug())
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_extern_convert_any(&self, object: V<Object>, is_nullable: bool) -> V<Object> {
        rt::object!(
            end = Label::<LabelBase<false, Object>>::construct_assembler_ptr_3(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if is_nullable {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_bind_if(
                ConditionWithHint::new(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    ))
                    .is_null(object, WASM_ANY_REF.to_value_type()),
                    BranchHint::None,
                ),
                state.p(),
            ) {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .control_flow_helper_goto(
                    end,
                    Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, HeapObject>(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                        )
                        .null(WASM_EXTERN_REF.to_value_type()),
                    )),
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        // TODO(jkummerow): Would be nice if we had type information to decide
        // which checks are necessary.
        // Perhaps move this lowering to the WasmGCTypedOptimizationReducer?
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .is_smi(object),
                BranchHint::None
            ),
            end,
            object,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        );
        let maybe_shared = SharedFlag::new(V8_FLAGS.wasm_shared.to_value());
        goto_if_not_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .has_instance_type(object, instance_types::WASM_CUSTOM_MAP_TYPE, maybe_shared),
                BranchHint::None
            ),
            end,
            object,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        );
        // For WasmCustomMaps, fetch or allocate their JS wrapper.
        let maybe_wrapper = V::<Object>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .load(
                object.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMap, js_wrapper) as i32,
            ),
        );
        goto_if_not_3!(
            self,
            ConditionWithHint::new(
                (*rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                ))
                .is_null(maybe_wrapper, WASM_EXTERN_REF.to_value_type()),
                BranchHint::False
            ),
            end,
            maybe_wrapper,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        );
        let wrapper: V<JSObject> = if matches!(self.asm().data().pipeline_kind(), TurboshaftPipelineKind::Wasm) {
            V::<JSObject>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .wasm_call_runtime(
                    self.asm().phase_zone(),
                    FunctionId::WasmExternConvertAny,
                    initializer_list::of(&[object.base]),
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .no_context_constant(),
                    CanThrow::new(true),
                ),
            )
        } else {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_runtime::<WasmExternConvertAny, _, JSObject, { WasmExternConvertAny::FUNCTION as i32 }, { WasmExternConvertAny::CAN_TRIGGER_LAZY_DEOPT }, WasmExternConvertAny>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).no_context_constant(), Ptr::to(&mut WasmExternConvertAnyArguments { object }))
        };
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .control_flow_helper_goto(end, Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, JSObject>(wrapper)));
        let result = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .control_flow_helper_bind(end, SourceLocation::current_if_debug())
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_annotation(&self, value: V<Object>, type_: ValueType) -> V<Object> {
        // Remove type annotation operations as they are not needed any more.
        value
    }

    #[inline]
    pub unsafe fn reduce_struct_get(
        &self,
        object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        frame_state: OptionalV<EagerFrameState>,
        type_: Ptr<StructType>,
        type_index: ModuleTypeIndex,
        field_index: i32,
        is_signed: bool,
        null_check: CheckForNull,
        memory_order: optional_2<u8>,
    ) -> V<Any> {
        let pair { first: explicit_null_check, second: implicit_null_check } =
            self.null_checks_for_struct_op(null_check, field_index);
        if explicit_null_check {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .trap_if_eager_frame_state(
                ConstOrV::from_v(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    ))
                    .is_null(V::from_v_wasm_struct_union(object), WASM_ANY_REF.to_value_type()),
                ),
                frame_state,
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let mut load_kind: LoadOpKind =
            if implicit_null_check { LoadOpKind::trap_on_null() } else { LoadOpKind::tagged_base() };
        if *type_.is_shared().to_ref() {
            load_kind = load_kind.shared_base();
        }
        if field_index == StructGetOp::DESC_FIELD_INDEX {
            // Can't use {load_map_field} because that doesn't support specifying
            // {LoadOp::Kind::trap_on_null}.
            let map = V::<Map>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .load(
                    object.base,
                    load_kind.immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    offset_of!(HeapObject, map) as i32,
                ),
            );
            if *type_.is_shared().to_ref() {
                unimplemented!();
            }
            if V8_FLAGS.wasm_merged_descriptors.to_value() {
                return V::from_v_map(map);
            }
            return V::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .load(
                    map.base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    offset_of!(Map, instance_descriptors) as i32,
                ),
            );
        }
        if !type_.mutability(field_index as u32) {
            load_kind = load_kind.immutable();
        }
        if memory_order.has_value() {
            // TODO(mliedtke): Support acquire release semantics if specified as the
            // memory order.
            load_kind = load_kind.atomic();
        }
        let repr = self.representation_for(type_.field(field_index as u32), is_signed);
        V::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .load(object.base, load_kind, repr, WasmStruct::field_offset(type_, field_index)),
        )
    }

    #[inline]
    pub unsafe fn reduce_struct_set(
        &self,
        object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        value: V<Any>,
        frame_state: OptionalV<EagerFrameState>,
        type_: Ptr<StructType>,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        mut memory_order: optional_2<u8>,
        write_barrier: WriteBarrierKind,
        kind: StructSetOpKind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if eq_value_value(memory_order.p(), Ptr::to(&mut atomic_memory_order::ACQ_REL)) {
            memory_order = optional_2::from_value(atomic_memory_order::SEQ_CST);
        }
        let pair { first: explicit_null_check, second: implicit_null_check } =
            self.null_checks_for_struct_op(null_check, field_index);
        if explicit_null_check {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .trap_if_eager_frame_state(
                ConstOrV::from_v(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    ))
                    .is_null(V::from_v_wasm_struct_union(object), WASM_ANY_REF.to_value_type()),
                ),
                frame_state,
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let mut store_kind: LoadOpKind =
            if implicit_null_check { LoadOpKind::trap_on_null() } else { LoadOpKind::tagged_base() };
        if memory_order.has_value() {
            store_kind = store_kind.atomic();
        }
        let repr = self.representation_for(type_.field(field_index as u32), true);
        // TODO(jkummerow): Be smarter when selecting the WriteBarrierKind:
        //  - if {value} is always an i31: NoWriteBarrier
        //  - if {value} is never an i31: PointerWriteBarrier
        // And apply the same logic to array_set.
        // DCHECK_IMPLIES(write_barrier == FullWriteBarrier, type->field(field_index).is_ref());
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .store_atomic_memory_order(
                object.base,
                value.base,
                store_kind,
                repr,
                write_barrier,
                memory_order,
                WasmStruct::field_offset(type_, field_index),
                0,
                matches!(kind, StructSetOpKind::Initialize),
                TRUSTED_POINTER_NULL_TAG,
            );
        V::from_op_index(OpIndex::invalid())
    }

    #[inline]
    pub unsafe fn reduce_struct_atomic_rmw(
        &self,
        object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOpBinOp,
        type_: Ptr<StructType>,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        memory_order: AtomicMemoryOrder,
    ) -> V<Word> {
        let pair { first: explicit_null_check, second: implicit_null_check } =
            self.null_checks_for_struct_op(null_check, field_index);
        if explicit_null_check {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .trap_if(
                ConstOrV::from_v(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    ))
                    .is_null(V::from_v_wasm_struct_union(object), WASM_ANY_REF.to_value_type()),
                ),
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let repr = self.representation_for(type_.field(field_index as u32), false);
        let offset = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .word_ptr_constant(WasmStruct::field_offset(type_, field_index).wrapping_sub(HEAP_OBJECT_TAG) as usize);
        let kind: MemoryAccessKind =
            if implicit_null_check { MemoryAccessKind::Trapping } else { MemoryAccessKind::Normal };
        if matches!(bin_op, AtomicRMWOpBinOp::CompareExchange) {
            V::<Word>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .atomic_compare_exchange(
                    V::from_v_wasm_struct_union(object),
                    offset,
                    expected.value(),
                    value,
                    repr.to_register_representation(),
                    repr,
                    kind,
                    RegisterRepresentation::tagged(),
                ),
            )
        } else {
            V::<Word>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .atomic_rmw(
                    V::from_v_wasm_struct_union(object),
                    offset,
                    value,
                    bin_op,
                    repr.to_register_representation(),
                    repr,
                    kind,
                    RegisterRepresentation::tagged(),
                ),
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_array_get(
        &self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        array_type: Ptr<ArrayType>,
        is_signed: bool,
        memory_order: optional_2<u8>,
        shared_base: SharedFlag,
    ) -> V<Any> {
        let is_mutable = array_type.mutability();
        let mut load_kind = LoadOpKind::tagged_base();
        if !is_mutable {
            load_kind = load_kind.immutable();
        }
        if memory_order.has_value() {
            load_kind = load_kind.atomic();
        }
        if *shared_base.to_ref() {
            load_kind = load_kind.shared_base();
        }
        V::from_op_index(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).load_optional_op_index(array.base, OptionalOpIndex::from_op_index(self.array_index_to_int_ptr::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(index).base), load_kind, self.representation_for(array_type.element_type(), is_signed), WasmArray::header_size_with_is_shared(array_type.is_shared()), array_type.element_type().value_kind_size_log2()))
    }

    #[inline]
    pub unsafe fn reduce_array_set(
        &self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        value: V<Any>,
        element_type: ValueType,
        is_shared: SharedFlag,
        mut memory_order: optional_2<u8>,
        write_barrier: WriteBarrierKind,
        kind: ArraySetOpKind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if eq_value_value(memory_order.p(), Ptr::to(&mut atomic_memory_order::ACQ_REL)) {
            memory_order = optional_2::from_value(atomic_memory_order::SEQ_CST);
        }
        let mut store_kind = LoadOpKind::tagged_base();
        if memory_order.has_value() {
            store_kind = store_kind.atomic();
        }
        // DCHECK_IMPLIES(write_barrier == FullWriteBarrier, element_type.is_ref());
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).store_optional_op_index_atomic_memory_order(array.base, OptionalOpIndex::from_op_index(self.array_index_to_int_ptr::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(index).base), value.base, store_kind, self.representation_for(element_type, true), write_barrier, memory_order, WasmArray::header_size_with_is_shared(is_shared), element_type.value_kind_size_log2(), matches!(kind, ArraySetOpKind::Initialize), TRUSTED_POINTER_NULL_TAG);
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_array_atomic_rmw(
        &self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOpBinOp,
        element_type: ValueType,
        is_shared: SharedFlag,
        memory_order: AtomicMemoryOrder,
    ) -> OpIndex {
        let repr = self.representation_for(element_type, false);
        let index_scaled = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_ptr_shift_left(ConstOrV::from_v(self.array_index_to_int_ptr::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(index)), <ConstOrV<Word32, u32>>::new(element_type.value_kind_size_log2() as u32));
        let offset = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .word_ptr_add(
            ConstOrV::from_v(index_scaled),
            ConstOrV::<Word64, usize, optional_2<usize>>::new(
                WasmArray::header_size_with_is_shared(is_shared).wrapping_sub(HEAP_OBJECT_TAG) as usize,
            ),
        );
        if matches!(bin_op, AtomicRMWOpBinOp::CompareExchange) {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .atomic_compare_exchange(
                V::from_v_wasm_array_union(array),
                offset,
                expected.value(),
                value,
                repr.to_register_representation(),
                repr,
                MemoryAccessKind::Normal,
                RegisterRepresentation::tagged(),
            )
        } else {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .atomic_rmw(
                V::from_v_wasm_array_union(array),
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
        &self,
        array: V<Union<WasmArray, WasmNull>>,
        frame_state: OptionalV<EagerFrameState>,
        null_check: CheckForNull,
        shared_base: SharedFlag,
    ) -> V<Word32> {
        let explicit_null_check = matches!(null_check, CheckForNull::WithNullCheck)
            && matches!(self.null_check_strategy, NullCheckStrategy::Explicit);
        let implicit_null_check = matches!(null_check, CheckForNull::WithNullCheck)
            && matches!(self.null_check_strategy, NullCheckStrategy::TrapHandler);
        if explicit_null_check {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .trap_if_eager_frame_state(
                ConstOrV::from_v(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    ))
                    .is_null(V::from_v_wasm_array_union(array), WASM_ANY_REF.to_value_type()),
                ),
                frame_state,
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let mut load_kind: LoadOpKind = if implicit_null_check {
            LoadOpKind::trap_on_null().immutable()
        } else {
            LoadOpKind::tagged_base().immutable()
        };
        if *shared_base.to_ref() {
            load_kind = load_kind.shared_base();
        }
        V::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .load(
                array.base,
                load_kind,
                self.representation_for(WASM_I32.to_value_type(), true),
                offset_of!(WasmArray, length) as i32,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_array(
        &self,
        rtt: V<Map>,
        length: V<Word32>,
        array_type: Ptr<ArrayType>,
    ) -> V<WasmArray> {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .trap_if_not(
                ConstOrV::from_v(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .uint32_less_than_or_equal(
                        ConstOrV::from_v(length),
                        <ConstOrV<Word32, u32>>::new(WasmArray::max_length(array_type) as u32),
                    ),
                ),
                trap_id::TRAP_ARRAY_TOO_LARGE,
            );
        let element_type = array_type.element_type();
        let is_shared = array_type.is_shared();
        // round_up(length * value_size, OBJECT_ALIGNMENT) =
        //   RoundDown(length * value_size + OBJECT_ALIGNMENT - 1,
        //             OBJECT_ALIGNMENT);
        let padded_length = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .word32_bitwise_and(
            ConstOrV::from_v(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .word32_add(
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                        )
                        .word32_mul(
                            ConstOrV::from_v(length),
                            <ConstOrV<Word32, u32>>::new(element_type.value_kind_size() as u32),
                        ),
                    ),
                    <ConstOrV<Word32, u32>>::new((OBJECT_ALIGNMENT - 1) as u32),
                ),
            ),
            <ConstOrV<Word32, u32>>::new(-OBJECT_ALIGNMENT as u32),
        );
        let mut a = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .allocate::<WasmArray>(
            ConstOrV::from_v(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .change_uint32_to_uint_ptr(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word32_add(
                        ConstOrV::from_v(padded_length),
                        <ConstOrV<Word32, u32>>::new(WasmArray::header_size_with_is_shared(is_shared) as u32),
                    ),
                ),
            ),
            if *is_shared.to_ref() { AllocationType::SharedOld } else { AllocationType::Young },
            if *is_shared.to_ref() { AllocationAlignment::DoubleAligned } else { AllocationAlignment::TaggedAligned },
        );
        // TODO(14108): The map and empty fixed array initialization should be an
        // immutable store.
        // not used for stores
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .initialize_field_field_access(
                a.p(),
                Ptr::to(&mut AccessBuilder::for_map(
                    if *is_shared.to_ref() {
                        WriteBarrierKind::MapWriteBarrier
                    } else {
                        WriteBarrierKind::NoWriteBarrier
                    },
                    is_shared,
                )),
                V::from_v_map(rtt),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .initialize_field_field_access(
                a.p(),
                Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash()),
                V::from_v_heap_object(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .root_constant_with_index(RootIndex::EmptyFixedArray),
                ),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .initialize_field_field_access(
                a.p(),
                Ptr::to(&mut AccessBuilder::for_wasm_array_length()),
                V::from_v_word32_word_with_bits(length),
            );
        // Note: Only the array header initialization is finished here, the elements
        // still need to be initialized by other code.
        let array = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .finish_initialization(a.p());
        array
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_struct(
        &self,
        rtt: V<Map>,
        struct_type: Ptr<StructType>,
        type_index: ModuleTypeIndex,
    ) -> V<WasmStruct> {
        // Only the WasmAllocateDescriptorStruct builtin can allocate descriptors.
        // DCHECK(!struct_type->is_descriptor());
        let size = WasmStruct::size(struct_type);
        let mut s = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .allocate::<WasmStruct>(
            ConstOrV::<Word64, usize, optional_2<usize>>::new(size as usize),
            if *struct_type.is_shared().to_ref() { AllocationType::SharedOld } else { AllocationType::Young },
            if *struct_type.is_shared().to_ref() {
                AllocationAlignment::DoubleAligned
            } else {
                AllocationAlignment::TaggedAligned
            },
        );
        // Objects allocated into old-space need a write barrier for initialization.
        // not used for stores
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .initialize_field_field_access(
                s.p(),
                Ptr::to(&mut AccessBuilder::for_map(
                    if *struct_type.is_shared().to_ref() {
                        WriteBarrierKind::MapWriteBarrier
                    } else {
                        WriteBarrierKind::NoWriteBarrier
                    },
                    struct_type.is_shared(),
                )),
                V::from_v_map(rtt),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .initialize_field_field_access(
                s.p(),
                Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash()),
                V::from_v_heap_object(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .root_constant_with_index(RootIndex::EmptyFixedArray),
                ),
            );
        // Note: Struct initialization isn't finished here, the user defined fields
        // still need to be initialized by other operations.
        let struct_value = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .finish_initialization(s.p());
        struct_value
    }

    #[inline]
    pub unsafe fn reduce_wasm_ref_func(
        &self,
        wasm_instance: V<WasmTrustedInstanceData>,
        function_index: u32,
    ) -> V<WasmFuncRef> {
        let func_refs = load_immutable_instance_field!(
            self,
            wasm_instance.base,
            MemoryRepresentation::tagged_pointer(),
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        );
        let maybe_func_ref = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .load_fixed_array_element(func_refs, function_index as i32);
        rt::object!(
            done = Label::<LabelBase<false, WasmFuncRef>>::construct_assembler_ptr_3(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_bind_if(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .is_smi(maybe_func_ref),
                    BranchHint::False,
                ),
                state.p(),
            ) {
                let from_builtin = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .call_wasm_builtin(Ptr::to(&mut WasmRefFuncArguments {
                    wasm_instance,
                    function_index: rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word32_constant(function_index),
                }));
                goto!(self, done, from_builtin, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer);
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_bind_else(state.p())
            {
                goto!(
                    self,
                    done,
                    V::<WasmFuncRef>::cast(maybe_func_ref),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        let result_value = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
        .parts()
        .1;
        result_value
    }

    #[inline]
    pub unsafe fn reduce_string_as_wtf16(&self, string: V<String>) -> V<String> {
        rt::object!(
            done = Label::<LabelBase<false, String>>::construct_assembler_ptr_3(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let instance_type = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .load_instance_type_field(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .load_map_field(V::from_v_string(string), SharedFlag::new(false)),
        );
        let string_representation = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .word32_bitwise_and(ConstOrV::from_v(instance_type), <ConstOrV<Word32, u32>>::new(STRING_REPRESENTATION_MASK));
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .word32_equal(ConstOrV::from_v(string_representation), <ConstOrV<Word32, u32>>::new(kSeqStringTag)),
                BranchHint::None
            ),
            done,
            string,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        );
        goto!(
            self,
            done,
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .wasm_call_builtin_through_jumptable(Ptr::to(&mut TupleV::from_value(string))),
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        );
        let result = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_string_prepare_for_get_code_unit(&self, original_string: V<Object>) -> OpIndex {
        // string
        // instance type
        // offset
        rt::object!(dispatch = LoopLabelObject::construct_object_2(self.asm(), SourceLocation::current_if_debug()));
        // string
        // instance type
        // offset
        rt::object!(
            direct_string = Label::<LabelBaseObject<false, Word32>>::construct_assembler_ptr(
                self.asm(),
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
            done = Label::<LabelBaseObject<false, Word64>>::construct_assembler_ptr(
                self.asm(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let original_type = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .load_instance_type_field(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .load_map_field(original_string, SharedFlag::new(false)),
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).control_flow_helper_goto_2::<_, _, _, Ptr<TupleObjectWord32ConstOrV>, TupleObjectWord32V, TupleObjectWord32ConstOrV, List1MachineLoweringReducer>(dispatch, Ptr::to(&mut TupleObjectWord32ConstOrV::with_3_values_0_word32(original_string, original_type, 0)));
        let (run_loop_672, string, instance_type, offset) = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .control_flow_helper_bind_loop::<_, _, _, TupleBoolObjectWord32>(dispatch, SourceLocation::current_if_debug())
        .parts();
        if run_loop_672 {
            {
                rt::object!(
                    thin_string = Label::<LabelBase_2<false>>::construct_assembler_ptr_3(
                        self.asm(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                rt::object!(
                    cons_string = Label::<LabelBase_2<false>>::construct_assembler_ptr_3(
                        self.asm(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .control_flow_helper_goto_if_object(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                        )
                        .word32_equal(
                            ConstOrV::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                                )
                                .word32_bitwise_and(
                                    ConstOrV::from_v(instance_type),
                                    <ConstOrV<Word32, u32>>::new(IS_INDIRECT_STRING_MASK),
                                ),
                            ),
                            <ConstOrV<Word32, u32>>::new(IS_DIRECT_STRING_TAG as u32),
                        ),
                        BranchHint::None,
                    ),
                    direct_string,
                    Ptr::to(&mut TupleObjectWord32ConstOrV::with_3_values_0_object(string, instance_type, offset)),
                );
                // Handle indirect strings.
                let string_representation = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .word32_bitwise_and(
                    ConstOrV::from_v(instance_type),
                    <ConstOrV<Word32, u32>>::new(STRING_REPRESENTATION_MASK),
                );
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                        )
                        .word32_equal(
                            ConstOrV::from_v(string_representation),
                            <ConstOrV<Word32, u32>>::new(kThinStringTag)
                        ),
                        BranchHint::None
                    ),
                    thin_string,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                );
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                        )
                        .word32_equal(
                            ConstOrV::from_v(string_representation),
                            <ConstOrV<Word32, u32>>::new(kConsStringTag)
                        ),
                        BranchHint::None
                    ),
                    cons_string,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                );
                // Sliced string.
                let new_offset = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .word32_add(
                    ConstOrV::from_v(offset),
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                        )
                        .untag_smi(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                            )
                            .load_field::<Smi>(string, Ptr::to(&mut AccessBuilder::for_sliced_string_offset())),
                        ),
                    ),
                );
                let parent = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .load_field::<Object>(string, Ptr::to(&mut AccessBuilder::for_sliced_string_parent()));
                let parent_type = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .load_instance_type_field(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .load_map_field(parent, SharedFlag::new(false)),
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).control_flow_helper_goto_2::<_, _, _, Ptr<TupleObjectWord32ConstOrV>, TupleObjectWord32V, TupleObjectWord32ConstOrV, List1MachineLoweringReducer>(dispatch, Ptr::to(&mut TupleObjectWord32ConstOrV::with_3_values_0_object(parent, parent_type, new_offset)));
                // Thin string.
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .control_flow_helper_bind_label(thin_string, SourceLocation::current_if_debug())
                .parts();
                let actual = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .load_field::<Object>(string, Ptr::to(&mut AccessBuilder::for_thin_string_actual()));
                let actual_type = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .load_instance_type_field(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .load_map_field(actual, SharedFlag::new(false)),
                );
                // ThinStrings always reference (internalized) direct strings.
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .control_flow_helper_goto_object(
                    direct_string,
                    Ptr::to(&mut TupleObjectWord32ConstOrV::with_3_values_0_object(actual, actual_type, offset)),
                );
                // Flat cons string. (Non-flat cons strings are ruled out by
                // string.as_wtf16.)
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .control_flow_helper_bind_label(cons_string, SourceLocation::current_if_debug())
                .parts();
                let first = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .load_field::<Object>(string, Ptr::to(&mut AccessBuilder::for_cons_string_first()));
                let first_type = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .load_instance_type_field(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .load_map_field(first, SharedFlag::new(false)),
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).control_flow_helper_goto_2::<_, _, _, Ptr<TupleObjectWord32ConstOrV>, TupleObjectWord32V, TupleObjectWord32ConstOrV, List1MachineLoweringReducer>(dispatch, Ptr::to(&mut TupleObjectWord32ConstOrV::with_3_values_0_object(first, first_type, offset)));
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_end_loop(dispatch);
        }
        {
            let (_, string, instance_type, offset) = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_bind_object(direct_string, SourceLocation::current_if_debug())
            .parts();
            let is_onebyte = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .word32_bitwise_and(ConstOrV::from_v(instance_type), <ConstOrV<Word32, u32>>::new(STRING_ENCODING_MASK));
            // Char width shift is 1 - (is_onebyte).
            let charwidth_shift = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .word32_sub(
                <ConstOrV<Word32, u32>>::new(1),
                ConstOrV::from_v(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word32_shift_right_logical(ConstOrV::from_v(is_onebyte), <ConstOrV<Word32, u32>>::new(3)),
                ),
            );
            rt::object!(
                external = Label::<LabelBase_2<false>>::construct_assembler_ptr_3(
                    self.asm(),
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            let string_representation = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .word32_bitwise_and(
                ConstOrV::from_v(instance_type),
                <ConstOrV<Word32, u32>>::new(STRING_REPRESENTATION_MASK),
            );
            goto_if!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word32_equal(
                        ConstOrV::from_v(string_representation),
                        <ConstOrV<Word32, u32>>::new(kExternalStringTag)
                    ),
                    BranchHint::None
                ),
                external,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            );
            // Sequential string.
            // DCHECK_EQ(AccessBuilder::for_seq_one_byte_string_character().header_size,
            //     AccessBuilder::for_seq_two_byte_string_character().header_size);
            let chars_start_offset = AccessBuilder::for_seq_one_byte_string_character().header_size;
            let final_offset = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .word32_add(
                <ConstOrV<Word32, u32>>::new(chars_start_offset.wrapping_sub(HEAP_OBJECT_TAG) as u32),
                ConstOrV::from_v(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word32_shift_left(ConstOrV::from_v(offset), ConstOrV::from_v(charwidth_shift)),
                ),
            );
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_goto_object::<_, usize>(
                done,
                Ptr::to(&mut {
                    let a = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .change_int32_to_int_ptr(<ConstOrV<Word32, u32>>::from_v(final_offset));
                    TupleObjectWord64ConstOrV::with_3_values_0_object(string, a, charwidth_shift)
                }),
            );
            // External string.
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_bind_label(external, SourceLocation::current_if_debug())
            .parts();
            // offset
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_goto_if_object(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word32_bitwise_and(
                        ConstOrV::from_v(instance_type),
                        <ConstOrV<Word32, u32>>::new(UNCACHED_EXTERNAL_STRING_MASK),
                    ),
                    BranchHint::None,
                ),
                done,
                Ptr::to(&mut TupleObjectWord64ConstOrV::with_3_values_0_word64_object(
                    string,
                    0,
                    CHAR_WIDTH_BAILOUT_SENTINEL,
                )),
            );
            let field_access = AccessBuilder::for_external_string_resource_data();
            let resource = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .load_external_pointer_from_object(
                string,
                field_access.offset,
                field_access.external_pointer_tag,
            );
            let shifted_offset = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .word32_shift_left(ConstOrV::from_v(offset), ConstOrV::from_v(charwidth_shift));
            let final_offset_external = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .word_ptr_add(
                ConstOrV::from_v(resource),
                ConstOrV::from_v(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .change_int32_to_int_ptr(ConstOrV::from_v(shifted_offset)),
                ),
            );
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_goto_object(
                done,
                Ptr::to(&mut TupleObjectWord64ConstOrV::with_3_values_0_word64_smi(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .smi_constant(Smi::from_int(0)),
                    final_offset_external,
                    charwidth_shift,
                )),
            );
        }
        let (_, base, final_offset, charwidth_shift) = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .control_flow_helper_bind_object(done, SourceLocation::current_if_debug())
        .parts();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .make_tuple_initializer_list(initializer_list::of(&[
                V::<Any>::from_v_object(base),
                V::<Any>::from_v_word64_word_with_bits(final_offset),
                V::<Any>::from_v_word32_word_with_bits(charwidth_shift),
            ]))
            .base
    }

    #[inline]
    pub unsafe fn should_lower_into_branch(&self, ig_index: OpIndex, check: Ptr<WasmTypeCheckOp>) -> bool {
        if !check.rtt().has_value() || !check.saturated_use_count.is(1) {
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
        let block =
            rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>)
                .current_input_block();
        if !block.contains(ig_index) {
            return false;
        }
        let branch = block
            .last_operation(self.asm().input_graph())
            .try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>();
        !branch.is_null() && branch.condition().eq(ig_index)
    }
}

rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as Construct_3: construct(&self) = Self::construct);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as Destroy_6: destroy(&self) = Self::destroy);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as Construct_3: construct(&self) = Self::construct);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as Destroy_6: destroy(&self) = Self::destroy);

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
    pub _of: PhantomData<Next>,
}

impl<Next: Copy> WasmLoweringReducer<Next> {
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
    pub unsafe fn array_index_to_int_ptr<T: Copy, U: Copy>(&self, index: V<Word32>) -> V<Word64>
    where
        Self: Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, V<Word32>>
            + ReduceIfReachableConstant<usize>,
    {
        rt::base_after!(
            <Self as Asm<T>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .change_uint32_to_uint_ptr(index)
    }

    #[inline]
    pub unsafe fn representation_for(&self, type_: ValueType, is_signed: bool) -> MemoryRepresentation {
        match type_.kind() {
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

    #[inline]
    pub unsafe fn object_is_unshared<T: Copy, U: Copy>(&self, object: V<HeapObject>) -> V<Word32>
    where
        Self: Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableWordBinop<Word64, V<Word64>>
            + ReduceIfReachableTaggedBitcast
            + ReduceIfReachableLoad
            + ReduceIfReachableComparison<V<Word64>, WordRepresentation>
            + ReduceIfReachableConstant<usize>,
    {
        let flags = rt::base_after!(
            <Self as Asm<T>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .load_page_flags(object);
        let is_shared = rt::base_after!(
            <Self as Asm<T>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .word_ptr_bitwise_and(
            ConstOrV::from_v(flags),
            ConstOrV::<Word64, usize, optional_2<usize>>::new(MemoryChunkFlag::IN_WRITABLE_SHARED_SPACE as usize),
        );
        rt::base_after!(
            <Self as Asm<T>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .word_ptr_equal(ConstOrV::from_v(is_shared), ConstOrV::<Word64, usize, optional_2<usize>>::new(0))
    }

    #[inline]
    pub unsafe fn reject_shared_wasm_objects_if_unshared<T: Copy, U: Copy>(
        &self,
        object: V<HeapObject>,
        config: WasmTypeCheckConfig,
        result_label: Ptr<Label<LabelBase<false, Word32>>>,
    ) where
        Self: Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<usize>
            + ReduceIfReachableWordBinop<Word64, V<Word64>>
            + ReduceIfReachableTaggedBitcast
            + ReduceIfReachableLoad
            + ReduceIfReachableComparison<V<Word64>, WordRepresentation>,
        LabelBase<false, Word32>: GotoIfNotWithAssemblerObject<T, Word32>,
    {
        if !V8_FLAGS.wasm_shared.to_value()
            || *config.to.is_shared().to_ref()
            || *config.from.is_shared().to_ref()
            || !config.from.is_reference_to(generic_kind::ANY)
        {
            return;
        }
        rt::base_after!(
            <Self as Asm<T>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .control_flow_helper_goto_if_not::<Word32, TupleConstOrV<ConstOrV<Word32, u32>>>(
            ConditionWithHint::new(self.object_is_unshared::<T, U>(object), BranchHint::True),
            result_label,
            Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .word32_constant_i32(0),
            )),
        );
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check_abstract<T: Copy, U: Copy>(
        &self,
        object: V<Object>,
        config: WasmTypeCheckConfig,
    ) -> V<Word32>
    where
        Label<LabelBase<false, Word32>>: Construct_2<T>,
        Self: Asm<T> + EmitWasmObjectCheck<Next>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableIsNull
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
            + ReduceIfReachableWordBinop<Word32, V<Word32>>
            + ReduceIfReachableWordBinop<Word64, V<Word64>>
            + ReduceIfReachableTaggedBitcast
            + ReduceIfReachableLoad
            + ReduceIfReachableComparison<V<Word64>, WordRepresentation>
            + ReduceIfReachableLoadExternalPointer
            + ReduceIfReachableShift<Word, V<Word>>,
        LabelBase<false, Word32>: GotoIfWithAssembler<T, Word32>
            + GotoIfNotWithAssemblerObject<T, Word32>
            + Goto<T, Word32>
            + Bind<T, Word32>,
    {
        let object_can_be_i31 = config.from.can_be_i31() || config.from.is_reference_to(generic_kind::EXTERN);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base = SharedFlag::new(V8_FLAGS.wasm_shared.to_value() && *config.from.is_shared().to_ref());
        let mut result = V::<Word32>::new();
        rt::object!(
            Label<LabelBase<false, Word32>>,
            end_label = <Label<LabelBase<false, Word32>> as Construct_2<T>>::construct(
                <Self as Asm<T>>::asm(self),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // DCHECK(config.to.is_abstract_ref());
        let to_kind = config.to.generic_kind();
        'once: {
            // The none-types only perform a null check. They need no control flow.
            if is_null_kind(to_kind) {
                result = (*rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                ))
                .is_null(object, config.from);
                break 'once;
            }
            let only_needs_not_smi_check = !config.to.can_be_i31()
                && is_heap_subtype_of(config.from.as_non_i31().heap_type(), config.to.heap_type(), self.module);
            // Null checks performed by any other type check need control flow. We can
            // skip the null check if success is determined by a Smi check.
            if config.from.is_nullable()
                && !WASM_REF_I31.eq(config.to)
                && !(only_needs_not_smi_check && config.to.is_nullable())
            {
                let result_2: i32 = if config.to.is_nullable() { 1 } else { 0 };
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .control_flow_helper_goto_if::<Word32, TupleConstOrV<ConstOrV<Word32, u32>>>(
                    ConditionWithHint::new(
                        (*rt::base_after!(
                            <Self as Asm<T>>::asm(self),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        ))
                        .is_null(object, config.from),
                        BranchHint::False,
                    ),
                    end_label,
                    Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                        rt::base_after!(
                            <Self as Asm<T>>::asm(self),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .word32_constant_i32(result_2),
                    )),
                );
            }
            // i31 is special in that the Smi check is the last thing to do.
            if to_kind == generic_kind::I31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                result = if object_can_be_i31 {
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .is_smi(object)
                } else {
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .word32_constant_i32(0)
                };
                break 'once;
            }
            if only_needs_not_smi_check {
                result = if object_can_be_i31 {
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .word32_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                <Self as Asm<T>>::asm(self),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                            )
                            .is_smi(object),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    )
                } else {
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .word32_constant_i32(1)
                };
                break 'once;
            }
            if object_can_be_i31 {
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .control_flow_helper_goto_if::<Word32, TupleConstOrV<ConstOrV<Word32, u32>>>(
                    ConditionWithHint::new(
                        rt::base_after!(
                            <Self as Asm<T>>::asm(self),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .is_smi(object),
                        BranchHint::False,
                    ),
                    end_label,
                    Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(if config.to.can_be_i31() {
                        1
                    } else {
                        0
                    })),
                );
            }
            if to_kind == generic_kind::EQ {
                self.reject_shared_wasm_objects_if_unshared::<T, U>(V::cast(object), config, end_label);
                // TODO(jkummerow): Here and elsewhere in this file, use
                // {LoadImmutableMapField} whenever the input is guaranteed to be a
                // Wasm object (i.e. not a string).
                self.reject_non_wasm_object::<T, U>(
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .load_map_field(V::from_v_heap_object(V::cast(object)), SharedFlag::new(false)),
                    end_label,
                );
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .control_flow_helper_goto::<Word32, TupleConstOrV<ConstOrV<Word32, u32>>>(
                    end_label,
                    Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1)),
                );
                break 'once;
            }
            if to_kind == generic_kind::ARRAY {
                self.reject_shared_wasm_objects_if_unshared::<T, U>(V::cast(object), config, end_label);
                result = rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .has_instance_type(object, instance_types::WASM_ARRAY_TYPE, shared_base);
                break 'once;
            }
            if to_kind == generic_kind::STRUCT {
                self.reject_shared_wasm_objects_if_unshared::<T, U>(V::cast(object), config, end_label);
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .control_flow_helper_goto_if::<Word32, TupleConstOrV<ConstOrV<Word32, u32>>>(
                    ConditionWithHint::new(
                        rt::base_after!(
                            <Self as Asm<T>>::asm(self),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .has_instance_type(
                            object,
                            instance_types::WASM_STRUCT_TYPE,
                            shared_base,
                        ),
                        BranchHint::True,
                    ),
                    end_label,
                    Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1)),
                );
                // Only the first access to an object needs to set the right
                // right {shared_base} as long as that's only used for TSan, but let's
                // be consistent and future-proof.
                result = rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .has_instance_type(object, instance_types::WASM_CUSTOM_MAP_TYPE, shared_base);
                break 'once;
            }
            if to_kind == generic_kind::STRING || to_kind == generic_kind::EXTERN_STRING {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type = rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .load_instance_type_field(
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .load_map_field(object, shared_base),
                );
                result = rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .uint32_less_than(
                    ConstOrV::from_v(instance_type),
                    <ConstOrV<Word32, u32>>::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                );
                break 'once;
            }
            unreachable!();
        }
        // DCHECK(__ generating_unreachable_operations() || result.valid());
        rt::base_after!(
            <Self as Asm<T>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .control_flow_helper_goto::<Word32, TupleConstOrV<ConstOrV<Word32, u32>>>(
            end_label,
            Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::new(result)),
        );
        let final_result = rt::base_after!(
            <Self as Asm<T>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .control_flow_helper_bind::<Word32>(end_label, SourceLocation::current_if_debug())
        .parts()
        .1;
        final_result
    }

    #[inline]
    pub unsafe fn trap_on_shared_wasm_objects_if_unshared<T: Copy, U: Copy>(
        &self,
        object: V<HeapObject>,
        config: WasmTypeCheckConfig,
        frame_state: OptionalV<EagerFrameState>,
    ) where
        Self: Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableTrapIf
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableWordBinop<Word64, V<Word64>>
            + ReduceIfReachableTaggedBitcast
            + ReduceIfReachableLoad
            + ReduceIfReachableComparison<V<Word64>, WordRepresentation>,
    {
        if !V8_FLAGS.wasm_shared.to_value()
            || *config.to.is_shared().to_ref()
            || *config.from.is_shared().to_ref()
            || !config.from.is_reference_to(generic_kind::ANY)
        {
            return;
        }
        rt::base_after!(
            <Self as Asm<T>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .trap_if_not_eager_frame_state(
            ConstOrV::from_v(self.object_is_unshared::<T, U>(object)),
            frame_state,
            trap_id::TRAP_ILLEGAL_CAST,
        );
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast_abstract<T: Copy, U: Copy>(
        &self,
        object: V<Object>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object>
    where
        Label<LabelBase_2<false>>: Construct<T>,
        Self: Asm<T> + EmitWasmObjectCheck<Next>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableTrapIf
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableIsNull
            + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
            + ReduceIfReachableWordBinop<Word32, V<Word32>>
            + ReduceIfReachableWordBinop<Word64, V<Word64>>
            + ReduceIfReachableTaggedBitcast
            + ReduceIfReachableLoad
            + ReduceIfReachableComparison<V<Word64>, WordRepresentation>
            + ReduceIfReachableLoadExternalPointer
            + ReduceIfReachableShift<Word, V<Word>>,
        LabelBase_2<false>: GotoIfWithAssemblerTuple<T> + GotoTuple_2<T> + Bind_2<T>,
    {
        let object_can_be_i31 = config.from.can_be_i31() || config.from.is_reference_to(generic_kind::EXTERN);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base = SharedFlag::new(V8_FLAGS.wasm_shared.to_value() && *config.from.is_shared().to_ref());
        rt::object!(
            Label<LabelBase_2<false>>,
            end_label = <Label<LabelBase_2<false>> as Construct<T>>::construct(
                <Self as Asm<T>>::asm(self),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // DCHECK(config.to.is_abstract_ref());
        let to_kind = config.to.generic_kind();
        'once: {
            // The none-types only perform a null check.
            if is_null_kind(to_kind) {
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .trap_if_not_eager_frame_state(
                    ConstOrV::from_v(
                        (*rt::base_after!(
                            <Self as Asm<T>>::asm(self),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        ))
                        .is_null(object, config.from),
                    ),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                break 'once;
            }
            let only_needs_not_smi_check = !config.to.can_be_i31()
                && is_heap_subtype_of(config.from.as_non_i31().heap_type(), config.to.heap_type(), self.module);
            // Null checks performed by any other type cast can only be skipped if
            // a Smi check is the only operation we'll need.
            if config.from.is_nullable()
                && !WASM_REF_I31.eq(config.to)
                && !(only_needs_not_smi_check && config.to.is_nullable())
            {
                let is_null = (*rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                ))
                .is_null(object, config.from);
                if config.to.is_nullable() {
                    goto_if!(self, ConditionWithHint::new(is_null, BranchHint::False), end_label);
                } else if !V8_FLAGS.wasm_skip_null_checks.to_value() {
                    // TODO(jkummerow): Consider using a trapping map load instead, and
                    // adjusting its message to be "illegal cast" instead of "null deref".
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .trap_if_eager_frame_state(
                        ConstOrV::from_v(is_null),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                }
            }
            if to_kind == generic_kind::I31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                let success: V<Word32> = if object_can_be_i31 {
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .is_smi(object)
                } else {
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .word32_constant_i32(0)
                };
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .trap_if_not_eager_frame_state(
                    ConstOrV::from_v(success),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                break 'once;
            }
            if only_needs_not_smi_check {
                if object_can_be_i31 {
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .trap_if_eager_frame_state(
                        ConstOrV::from_v(
                            rt::base_after!(
                                <Self as Asm<T>>::asm(self),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                            )
                            .is_smi(object),
                        ),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                }
                break 'once;
            }
            if object_can_be_i31 {
                if config.to.can_be_i31() {
                    goto_if!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(
                                <Self as Asm<T>>::asm(self),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                            )
                            .is_smi(object),
                            BranchHint::False
                        ),
                        end_label
                    );
                } else {
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .trap_if_eager_frame_state(
                        ConstOrV::from_v(
                            rt::base_after!(
                                <Self as Asm<T>>::asm(self),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                            )
                            .is_smi(object),
                        ),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                }
            }
            if to_kind == generic_kind::EQ {
                self.trap_on_shared_wasm_objects_if_unshared::<T, U>(V::cast(object), config, frame_state);
                self.trap_on_non_wasm_object::<T, U>(
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .load_map_field(V::from_v_heap_object(V::cast(object)), shared_base),
                    frame_state,
                );
                break 'once;
            }
            if to_kind == generic_kind::ARRAY {
                self.trap_on_shared_wasm_objects_if_unshared::<T, U>(V::cast(object), config, frame_state);
                // Same as above.
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .trap_if_not_eager_frame_state(
                    ConstOrV::from_v(
                        rt::base_after!(
                            <Self as Asm<T>>::asm(self),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .has_instance_type(
                            object,
                            instance_types::WASM_ARRAY_TYPE,
                            shared_base,
                        ),
                    ),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                break 'once;
            }
            if to_kind == generic_kind::STRUCT {
                self.trap_on_shared_wasm_objects_if_unshared::<T, U>(V::cast(object), config, frame_state);
                rt::object!(
                    Label<LabelBase_2<false>>,
                    fallthrough = <Label<LabelBase_2<false>> as Construct<T>>::construct(
                        <Self as Asm<T>>::asm(self),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(
                            <Self as Asm<T>>::asm(self),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .has_instance_type(
                            object,
                            instance_types::WASM_STRUCT_TYPE,
                            shared_base
                        ),
                        BranchHint::True
                    ),
                    fallthrough
                );
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .trap_if_not_eager_frame_state(
                    ConstOrV::from_v(
                        rt::base_after!(
                            <Self as Asm<T>>::asm(self),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .has_instance_type(
                            object,
                            instance_types::WASM_CUSTOM_MAP_TYPE,
                            shared_base,
                        ),
                    ),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                goto!(self, fallthrough);
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .control_flow_helper_bind_label(fallthrough, SourceLocation::current_if_debug())
                .parts();
                break 'once;
            }
            if to_kind == generic_kind::STRING || to_kind == generic_kind::EXTERN_STRING {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type = rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .load_instance_type_field(
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .load_map_field(object, shared_base),
                );
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .trap_if_not_eager_frame_state(
                    ConstOrV::from_v(
                        rt::base_after!(
                            <Self as Asm<T>>::asm(self),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .uint32_less_than(
                            ConstOrV::from_v(instance_type),
                            <ConstOrV<Word32, u32>>::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                        ),
                    ),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                break 'once;
            }
            unreachable!();
        }
        goto!(self, end_label);
        rt::base_after!(
            <Self as Asm<T>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .control_flow_helper_bind_label(end_label, SourceLocation::current_if_debug())
        .parts();
        object
    }

    #[inline]
    pub unsafe fn load_immediate_super_rtt<T: Copy, U: Copy>(&self, map: V<Map>) -> V<Object>
    where
        Self: Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableLoad,
    {
        V::from_op_index(
            rt::base_after!(
                <Self as Asm<T>>::asm(self),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .load(
                map.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(Map, dependent_code) as i32,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast_rtt<T: Copy, U: Copy>(
        &self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object>
    where
        Label<LabelBase_2<false>>: Construct<T>,
        Self: Asm<T> + EmitWasmTypeCheckRtt<Next>,
        LabelBase_2<false>: GotoIfNotWithAssembler<T> + GotoIfWithAssemblerTuple<T> + GotoTuple_2<T> + Bind_2<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            ReduceIfReachableTrapIf + ReduceIfReachableConstant<usize>,
    {
        // DCHECK(rtt.has_value());
        rt::object!(
            Label<LabelBase_2<false>>,
            end_label = <Label<LabelBase_2<false>> as Construct<T>>::construct(
                <Self as Asm<T>>::asm(self),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // TODO(jkummerow): Consider using a trapping map load instead of the null
        // check, and adjusting its message to be "illegal cast" instead of "null
        // deref".
        <Self as EmitWasmTypeCheckRtt<Next>>::emit_wasm_type_check_rtt(
            self,
            object,
            rtt.value(),
            config,
            V8_FLAGS.wasm_skip_null_checks.to_value(),
            move |condition: ConditionWithHint, early_exit: EarlyExitConfig<Next>| {
                if early_exit.result_value {
                    if early_exit.negated {
                        rt::base_after!(
                            <Self as Asm<T>>::asm(self),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .control_flow_helper_goto_if_not_label(
                            condition,
                            end_label,
                            rt::zeroed!(tuple_0),
                        );
                    } else {
                        goto_if!(self, condition, end_label);
                    }
                } else if early_exit.negated {
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .trap_if_not_eager_frame_state(
                        ConstOrV::from_v(condition.condition()),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                } else {
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .trap_if_eager_frame_state(
                        ConstOrV::from_v(condition.condition()),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                }
            },
            move |condition: V<Word32>| {
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .trap_if_not_eager_frame_state(
                    ConstOrV::from_v(condition),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                goto!(self, end_label);
            },
        );
        rt::base_after!(
            <Self as Asm<T>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .control_flow_helper_bind_label(end_label, SourceLocation::current_if_debug())
        .parts();
        object
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check_rtt<T: Copy, U: Copy>(
        &self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<Word32>
    where
        Label<LabelBase<false, Word32>>: Construct_2<T>,
        Self: Asm<T> + EmitWasmTypeCheckRtt<Next>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<usize>,
        LabelBase<false, Word32>: GotoIfNotWithAssemblerObject<T, Word32>
            + GotoIfWithAssembler<T, Word32>
            + Goto<T, Word32>
            + Bind<T, Word32>,
    {
        // DCHECK(rtt.has_value());
        rt::object!(
            Label<LabelBase<false, Word32>>,
            end_label = <Label<LabelBase<false, Word32>> as Construct_2<T>>::construct(
                <Self as Asm<T>>::asm(self),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        <Self as EmitWasmTypeCheckRtt<Next>>::emit_wasm_type_check_rtt(
            self,
            object,
            rtt.value(),
            config,
            false,
            move |condition: ConditionWithHint, early_exit: EarlyExitConfig<Next>| {
                if early_exit.negated {
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .control_flow_helper_goto_if_not::<Word32, TupleConstOrV<ConstOrV<Word32, u32>>>(
                        condition,
                        end_label,
                        Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_bool(early_exit.result_value)),
                    );
                } else {
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .control_flow_helper_goto_if::<Word32, TupleConstOrV<ConstOrV<Word32, u32>>>(
                        condition,
                        end_label,
                        Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_bool(early_exit.result_value)),
                    );
                }
            },
            move |condition: V<Word32>| {
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .control_flow_helper_goto::<Word32, TupleConstOrV<ConstOrV<Word32, u32>>>(
                    end_label,
                    Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::new(condition)),
                );
            },
        );
        let result = rt::base_after!(
            <Self as Asm<T>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .control_flow_helper_bind::<Word32>(end_label, SourceLocation::current_if_debug())
        .parts()
        .1;
        result
    }

    /// Same checks as reduce_wasm_type_check_rtt, jumping to {if_true} or {if_false}
    /// instead of producing a value.
    #[inline]
    pub unsafe fn branch_on_wasm_type_check_rtt<T: Copy, U: Copy>(
        &self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        if_true: Ptr<Block>,
        if_false: Ptr<Block>,
        hint: BranchHint,
    ) where
        Self: EmitWasmTypeCheckRtt<Next> + Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            GotoIfNot + GotoIf + ReduceIfReachableBranch,
    {
        <Self as EmitWasmTypeCheckRtt<Next>>::emit_wasm_type_check_rtt(
            self,
            object,
            rtt,
            config,
            false,
            move |condition: ConditionWithHint, early_exit: EarlyExitConfig<Next>| {
                let target: Ptr<Block> = if early_exit.result_value { if_true } else { if_false };
                if early_exit.negated {
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .goto_if_not(condition, target);
                } else {
                    rt::base_after!(
                        <Self as Asm<T>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .goto_if(condition, target);
                }
            },
            move |condition: V<Word32>| {
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .branch(ConditionWithHint::new(condition, hint), if_true, if_false);
            },
        );
    }

    #[inline]
    pub unsafe fn lower_global_set_or_get<T: Copy, U: Copy>(
        &self,
        instance: V<WasmTrustedInstanceData>,
        value: V<Any>,
        global: Ptr<WasmGlobal>,
        mode: WasmLoweringReducerGlobalMode,
    ) -> OpIndex
    where
        Self: Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableLoad
            + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, V<Word32>>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableStore,
    {
        let is_mutable = global.mutability;
        // DCHECK_IMPLIES(!is_mutable, mode == GlobalMode::Load);
        if is_mutable && global.imported {
            let buffers = V::<FixedArray>::from_op_index(
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .load(
                    instance.base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET as i32,
                ),
            );
            let offsets = V::<FixedArray>::from_op_index(
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .load(
                    instance.base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET as i32,
                ),
            );
            let buffer = V::<Union<ByteArray, FixedArray>>::from_op_index(
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .load(
                    buffers.base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::any_tagged(),
                    <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                        global.mutable_imported_global_index as i32,
                    ),
                ),
            );
            let offset_from_tagged_buffer = rt::base_after!(
                <Self as Asm<T>>::asm(self),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .change_uint32_to_uint_ptr(V::from_op_index(
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .load_optional_op_index(
                    offsets.base,
                    OptionalOpIndex::from_op_index(OpIndex::invalid()),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::uint32(),
                    FixedUInt32Array::offset_of_element_at(global.mutable_imported_global_index as i32),
                    0,
                ),
            ));
            // Note: We need to use `{Load,Store}Op::Kind::tagged_base()` below for
            // correct typing, but that automatically subtracts `HEAP_OBJECT_TAG` so we
            // explicitly add it back as immediate offset.
            // This results in a more compact memory operand (no immediate).
            if matches!(mode, WasmLoweringReducerGlobalMode::Load) {
                return rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .load_optional_op_index(
                    buffer.base,
                    OptionalOpIndex::from_op_index(offset_from_tagged_buffer.base),
                    LoadOpKind::tagged_base(),
                    self.representation_for(global.type_, true),
                    HEAP_OBJECT_TAG,
                    0,
                );
            } else {
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .store_optional_op_index(
                    buffer.base,
                    OptionalOpIndex::from_op_index(offset_from_tagged_buffer.base),
                    value.base,
                    LoadOpKind::tagged_base(),
                    self.representation_for(global.type_, true),
                    if global.type_.is_ref() {
                        WriteBarrierKind::FullWriteBarrier
                    } else {
                        WriteBarrierKind::NoWriteBarrier
                    },
                    HEAP_OBJECT_TAG,
                    0,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
            }
            OpIndex::invalid()
        } else if global.type_.is_ref() {
            let buffer = V::<FixedArray>::from_op_index(
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .load(
                    instance.base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    WasmTrustedInstanceData::TAGGED_GLOBALS_BUFFER_OFFSET as i32,
                ),
            );
            let offset = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(*global.index_in_buffer() as i32);
            if matches!(mode, WasmLoweringReducerGlobalMode::Load) {
                let mut load_kind = LoadOpKind::tagged_base();
                if !is_mutable {
                    load_kind = load_kind.immutable();
                }
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .load(buffer.base, load_kind, MemoryRepresentation::any_tagged(), offset)
            } else {
                // TODO(jkummerow): Set {WriteBarrierKind::PointerWriteBarrier} when
                // we know that {value} cannot be a Smi.
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .store(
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
            let buffer = V::<ByteArray>::from_op_index(
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .load(
                    instance.base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    WasmTrustedInstanceData::UNTAGGED_GLOBALS_BUFFER_OFFSET as i32,
                ),
            );
            let offset = <PrimitiveArrayBase<ByteArray, u8>>::offset_of_element_at(*global.index_in_buffer() as i32);
            if matches!(mode, WasmLoweringReducerGlobalMode::Load) {
                let mut load_kind = LoadOpKind::tagged_base();
                if !is_mutable {
                    load_kind = load_kind.immutable();
                }
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .load(buffer.base, load_kind, self.representation_for(global.type_, true), offset)
            } else {
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .store(
                    buffer.base,
                    value.base,
                    LoadOpKind::tagged_base(),
                    self.representation_for(global.type_, true),
                    WriteBarrierKind::NoWriteBarrier,
                    offset,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
                OpIndex::invalid()
            }
        }
    }

    #[inline]
    pub unsafe fn reject_non_wasm_object<T: Copy, U: Copy>(
        &self,
        map: V<Map>,
        result_label: Ptr<Label<LabelBase<false, Word32>>>,
    ) where
        Self: EmitWasmObjectCheck<Next> + Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<usize>,
        LabelBase<false, Word32>: GotoIfNotWithAssemblerObject<T, Word32>,
    {
        <Self as EmitWasmObjectCheck<Next>>::emit_wasm_object_check(
            self,
            map,
            move |condition: ConditionWithHint, early_exit: EarlyExitConfig<Next>| {
                // DCHECK(early_exit.negated && !early_exit.result_value);
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .control_flow_helper_goto_if_not::<Word32, TupleConstOrV<ConstOrV<Word32, u32>>>(
                    condition,
                    result_label,
                    Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0)),
                );
            },
        );
    }

    #[inline]
    pub unsafe fn trap_on_non_wasm_object<T: Copy, U: Copy>(&self, map: V<Map>, frame_state: OptionalV<EagerFrameState>)
    where
        Self: EmitWasmObjectCheck<Next> + Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            ReduceIfReachableTrapIf + ReduceIfReachableConstant<usize>,
    {
        <Self as EmitWasmObjectCheck<Next>>::emit_wasm_object_check(
            self,
            map,
            move |condition: ConditionWithHint, early_exit: EarlyExitConfig<Next>| {
                // DCHECK(early_exit.negated && !early_exit.result_value);
                rt::base_after!(
                    <Self as Asm<T>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .trap_if_not_eager_frame_state(
                    ConstOrV::from_v(condition.condition()),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
            },
        );
    }

    #[inline]
    pub unsafe fn null_checks_for_struct_op(&self, null_check: CheckForNull, field_index: i32) -> pair<bool, bool> {
        let explicit_null_check = matches!(null_check, CheckForNull::WithNullCheck)
            && (matches!(self.null_check_strategy, NullCheckStrategy::Explicit)
                || field_index > MAX_STRUCT_FIELD_INDEX_FOR_IMPLICIT_NULL_CHECK);
        let implicit_null_check = matches!(null_check, CheckForNull::WithNullCheck) && !explicit_null_check;
        pair::with_u1(explicit_null_check, implicit_null_check)
    }
}

pub const IS_DIRECT_STRING_TAG: i32 = 0;

impl
    WasmLoweringReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
        >,
    >
{
    /// Checks that {map} is the map of a Wasm object (one of the Wasm object
    /// instance types, or a WasmCustomMap); otherwise, the type check fails: this
    /// early exit is passed to {early_exit_handler} (see EmitWasmTypeCheckRtt).
    #[inline]
    pub unsafe fn emit_wasm_object_check(
        &self,
        map: V<Map>,
        early_exit_handler: impl Fn(
            ConditionWithHint,
            EarlyExitConfig<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >,
        ) + Copy,
    ) {
        let instance_type = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .load_instance_type_field(map);
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .word32_sub(
            ConstOrV::from_v(instance_type),
            <ConstOrV<Word32, u32>>::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
        );
        let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerMachineOptimizationReducer);
        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .control_flow_helper_bind_if(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .uint32_less_than(
                        <ConstOrV<Word32, u32>>::new(
                            (instance_types::LAST_WASM_OBJECT_TYPE as u32)
                                .wrapping_sub(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
                        ),
                        <ConstOrV<Word32, u32>>::from_v(comparison_value),
                    ),
                    BranchHint::False,
                ),
                state.p(),
            )
        {
            early_exit_handler(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word32_equal(
                        <ConstOrV<Word32, u32>>::from_v(comparison_value),
                        <ConstOrV<Word32, u32>>::new(
                            (instance_types::WASM_CUSTOM_MAP_TYPE as u32)
                                .wrapping_sub(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
                        ),
                    ),
                    BranchHint::True,
                ),
                EarlyExitConfig::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                > {
                    negated: true,
                    result_value: false,
                    _of: PhantomData,
                },
            );
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .control_flow_helper_finish_if_block(state.p());
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer)
            .control_flow_helper_end_if(state.p());
    }

    /// Emits the checks of a type check or cast against {rtt}. Each check that
    /// can determine the result early is passed to {early_exit_handler}, with its
    /// condition and an EarlyExitConfig. The last comparison, which determines
    /// the result otherwise, is passed to {result_handler}.
    /// With {skip_failing_null_check}, there is no check for null when null
    /// fails the type check (for casts with --wasm-skip-null-checks).
    #[inline]
    pub unsafe fn emit_wasm_type_check_rtt(
        &self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        early_exit_handler: impl Fn(
            ConditionWithHint,
            EarlyExitConfig<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >,
        ) + Copy,
        result_handler: impl Fn(V<Word32>) + Copy,
    ) {
        let rtt_depth = get_subtyping_depth(self.module, config.to.ref_index());
        let object_can_be_i31 = config.from.can_be_i31();
        let is_cast_from_any = config.from.is_reference_to(generic_kind::ANY);
        // Non-shared anyref may contain shared objects.
        let shared_base = SharedFlag::new(
            V8_FLAGS.wasm_shared.to_value()
                && (*config.from.is_shared().to_ref() || config.from.is_reference_to(generic_kind::ANY)),
        );
        let only_needs_not_smi_check = !config.to.can_be_i31()
            && is_heap_subtype_of(config.from.as_non_i31().heap_type(), config.to.heap_type(), self.module)
            && !(self.module.type_(config.to.ref_index()).has_descriptor()
                && matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly));
        if config.from.is_nullable()
            && if config.to.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            early_exit_handler(
                ConditionWithHint::new(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    ))
                    .is_null(object, WASM_ANY_REF.to_value_type()),
                    BranchHint::False,
                ),
                EarlyExitConfig::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                > {
                    negated: false,
                    result_value: config.to.is_nullable(),
                    _of: PhantomData,
                },
            );
        }
        if only_needs_not_smi_check {
            result_handler(if object_can_be_i31 {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .word32_equal(
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .is_smi(object),
                    ),
                    <ConstOrV<Word32, u32>>::new(0),
                )
            } else {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .word32_constant_i32(1)
            });
            return;
        }
        if object_can_be_i31 {
            early_exit_handler(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .is_smi(object),
                    BranchHint::None,
                ),
                EarlyExitConfig::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                > {
                    negated: false,
                    result_value: config.to.can_be_i31(),
                    _of: PhantomData,
                },
            );
        }
        let map = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .load_map_field(object, shared_base);
        // DCHECK_IMPLIES(module->type(config.to.ref_index()).is_final, config.exactness != MayBeSubtype);
        if matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly) {
            result_handler(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .tagged_equal(V::from_v_map(map), V::from_v_map(rtt)),
            );
        } else if matches!(config.exactness, SubtypeCheckExactness::ExactMatchLastSupertype) {
            // This only used for custom descriptors, and only structs can have them.
            // DCHECK_EQ(config.to.ref_type_kind(), wasm::RefTypeKind::Struct);
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                self.emit_wasm_object_check(map, early_exit_handler);
            }
            let maybe_match = self
                .load_immediate_super_rtt::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(
                    map,
                );
            result_handler(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .tagged_equal(V::from_v_object(maybe_match), V::from_v_map(rtt)),
            );
        } else {
            // DCHECK_EQ(config.exactness, MayBeSubtype);
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            early_exit_handler(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .tagged_equal(V::<MaybeObject>::from_v_map(map), V::<MaybeObject>::from_v_map(rtt)),
                    BranchHint::True,
                ),
                EarlyExitConfig::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                > {
                    negated: false,
                    result_value: true,
                    _of: PhantomData,
                },
            );
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                self.emit_wasm_object_check(map, early_exit_handler);
            }
            let type_info = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .load_wasm_type_info(map);
            // DCHECK_GE(rtt_depth, 0);
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
                let supertypes_length = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .untag_smi(V::from_op_index(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .load(
                        type_info.base,
                        LoadOpKind::tagged_base().immutable(),
                        MemoryRepresentation::tagged_signed(),
                        offset_of!(WasmTypeInfo, supertypes_length) as i32,
                    ),
                ));
                early_exit_handler(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .uint32_less_than(
                            <ConstOrV<Word32, u32>>::new(rtt_depth as u32),
                            <ConstOrV<Word32, u32>>::from_v(supertypes_length),
                        ),
                        BranchHint::True,
                    ),
                    EarlyExitConfig::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    > {
                        negated: true,
                        result_value: false,
                        _of: PhantomData,
                    },
                );
            }
            let maybe_match = V::<Object>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .load(
                    type_info.base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    WasmTypeInfo::SUPERTYPES_OFFSET.wrapping_add(TAGGED_SIZE.wrapping_mul(rtt_depth)),
                ),
            );
            result_handler(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .tagged_equal(V::from_v_object(maybe_match), V::from_v_map(rtt)),
            );
        }
    }
}

impl WasmLoweringReducer<StringEscapeAnalysisReducer> {
    #[inline]
    pub unsafe fn emit_wasm_object_check(
        &self,
        map: V<Map>,
        early_exit_handler: impl Fn(ConditionWithHint, EarlyExitConfig<StringEscapeAnalysisReducer>) + Copy,
    ) {
        let instance_type = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .load_instance_type_field(map);
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .word32_sub(
            ConstOrV::from_v(instance_type),
            <ConstOrV<Word32, u32>>::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
        );
        let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
        if rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .control_flow_helper_bind_if(
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .uint32_less_than(
                    <ConstOrV<Word32, u32>>::new(
                        (instance_types::LAST_WASM_OBJECT_TYPE as u32)
                            .wrapping_sub(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
                    ),
                    <ConstOrV<Word32, u32>>::from_v(comparison_value),
                ),
                BranchHint::False,
            ),
            state.p(),
        ) {
            early_exit_handler(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word32_equal(
                        <ConstOrV<Word32, u32>>::from_v(comparison_value),
                        <ConstOrV<Word32, u32>>::new(
                            (instance_types::WASM_CUSTOM_MAP_TYPE as u32)
                                .wrapping_sub(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
                        ),
                    ),
                    BranchHint::True,
                ),
                EarlyExitConfig::<StringEscapeAnalysisReducer> { negated: true, result_value: false, _of: PhantomData },
            );
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_finish_if_block(state.p());
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .control_flow_helper_end_if(state.p());
    }

    #[inline]
    pub unsafe fn emit_wasm_type_check_rtt(
        &self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        early_exit_handler: impl Fn(ConditionWithHint, EarlyExitConfig<StringEscapeAnalysisReducer>) + Copy,
        result_handler: impl Fn(V<Word32>) + Copy,
    ) {
        let rtt_depth = get_subtyping_depth(self.module, config.to.ref_index());
        let object_can_be_i31 = config.from.can_be_i31();
        let is_cast_from_any = config.from.is_reference_to(generic_kind::ANY);
        // Non-shared anyref may contain shared objects.
        let shared_base = SharedFlag::new(
            V8_FLAGS.wasm_shared.to_value()
                && (*config.from.is_shared().to_ref() || config.from.is_reference_to(generic_kind::ANY)),
        );
        let only_needs_not_smi_check = !config.to.can_be_i31()
            && is_heap_subtype_of(config.from.as_non_i31().heap_type(), config.to.heap_type(), self.module)
            && !(self.module.type_(config.to.ref_index()).has_descriptor()
                && matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly));
        if config.from.is_nullable()
            && if config.to.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            early_exit_handler(
                ConditionWithHint::new(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    ))
                    .is_null(object, WASM_ANY_REF.to_value_type()),
                    BranchHint::False,
                ),
                EarlyExitConfig::<StringEscapeAnalysisReducer> {
                    negated: false,
                    result_value: config.to.is_nullable(),
                    _of: PhantomData,
                },
            );
        }
        if only_needs_not_smi_check {
            result_handler(if object_can_be_i31 {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .word32_equal(
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                        )
                        .is_smi(object),
                    ),
                    <ConstOrV<Word32, u32>>::new(0),
                )
            } else {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .word32_constant_i32(1)
            });
            return;
        }
        if object_can_be_i31 {
            early_exit_handler(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .is_smi(object),
                    BranchHint::None,
                ),
                EarlyExitConfig::<StringEscapeAnalysisReducer> {
                    negated: false,
                    result_value: config.to.can_be_i31(),
                    _of: PhantomData,
                },
            );
        }
        let map = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .load_map_field(object, shared_base);
        // DCHECK_IMPLIES(module->type(config.to.ref_index()).is_final, config.exactness != MayBeSubtype);
        if matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly) {
            result_handler(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .tagged_equal(V::from_v_map(map), V::from_v_map(rtt)),
            );
        } else if matches!(config.exactness, SubtypeCheckExactness::ExactMatchLastSupertype) {
            // This only used for custom descriptors, and only structs can have them.
            // DCHECK_EQ(config.to.ref_type_kind(), wasm::RefTypeKind::Struct);
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                self.emit_wasm_object_check(map, early_exit_handler);
            }
            let maybe_match = self.load_immediate_super_rtt::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(map);
            result_handler(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .tagged_equal(V::from_v_object(maybe_match), V::from_v_map(rtt)),
            );
        } else {
            // DCHECK_EQ(config.exactness, MayBeSubtype);
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            early_exit_handler(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .tagged_equal(V::<MaybeObject>::from_v_map(map), V::<MaybeObject>::from_v_map(rtt)),
                    BranchHint::True,
                ),
                EarlyExitConfig::<StringEscapeAnalysisReducer> { negated: false, result_value: true, _of: PhantomData },
            );
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                self.emit_wasm_object_check(map, early_exit_handler);
            }
            let type_info = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .load_wasm_type_info(map);
            // DCHECK_GE(rtt_depth, 0);
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
                let supertypes_length = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .untag_smi(V::from_op_index(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .load(
                        type_info.base,
                        LoadOpKind::tagged_base().immutable(),
                        MemoryRepresentation::tagged_signed(),
                        offset_of!(WasmTypeInfo, supertypes_length) as i32,
                    ),
                ));
                early_exit_handler(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                        )
                        .uint32_less_than(
                            <ConstOrV<Word32, u32>>::new(rtt_depth as u32),
                            <ConstOrV<Word32, u32>>::from_v(supertypes_length),
                        ),
                        BranchHint::True,
                    ),
                    EarlyExitConfig::<StringEscapeAnalysisReducer> {
                        negated: true,
                        result_value: false,
                        _of: PhantomData,
                    },
                );
            }
            let maybe_match = V::<Object>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .load(
                    type_info.base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    WasmTypeInfo::SUPERTYPES_OFFSET.wrapping_add(TAGGED_SIZE.wrapping_mul(rtt_depth)),
                ),
            );
            result_handler(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .tagged_equal(V::from_v_object(maybe_match), V::from_v_map(rtt)),
            );
        }
    }
}

rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as Asm<AssemblerWasmLoweringReducerMachineOptimizationReducer>: asm(&self) -> Ptr<AssemblerWasmLoweringReducerMachineOptimizationReducer> = Self::asm);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as Asm<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>: asm(&self) -> Ptr<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer> = Self::asm);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceGlobalGet: reduce_global_get(&self, instance: V<WasmTrustedInstanceData>, global: Ptr<WasmGlobal>) -> V<Any> = Self::reduce_global_get);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceGlobalGet: reduce_global_get(&self, instance: V<WasmTrustedInstanceData>, global: Ptr<WasmGlobal>) -> V<Any> = Self::reduce_global_get);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceGlobalSet: reduce_global_set(&self, instance: V<WasmTrustedInstanceData>, value: V<Any>, global: Ptr<WasmGlobal>) -> OpIndex = Self::reduce_global_set);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceGlobalSet: reduce_global_set(&self, instance: V<WasmTrustedInstanceData>, value: V<Any>, global: Ptr<WasmGlobal>) -> OpIndex = Self::reduce_global_set);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceRootConstant: reduce_root_constant(&self, index: RootIndex) -> OpIndex = Self::reduce_root_constant);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceRootConstant: reduce_root_constant(&self, index: RootIndex) -> OpIndex = Self::reduce_root_constant);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceIsRootConstant: reduce_is_root_constant(&self, object: OpIndex, index: RootIndex) -> V<Word32> = Self::reduce_is_root_constant);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceIsRootConstant: reduce_is_root_constant(&self, object: OpIndex, index: RootIndex) -> V<Word32> = Self::reduce_is_root_constant);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceNull: reduce_null(&self, type_: ValueType) -> OpIndex = Self::reduce_null);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceNull: reduce_null(&self, type_: ValueType) -> OpIndex = Self::reduce_null);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceIsNull: reduce_is_null(&self, object: OpIndex, type_: ValueType) -> V<Word32> = Self::reduce_is_null);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceIsNull: reduce_is_null(&self, object: OpIndex, type_: ValueType) -> V<Word32> = Self::reduce_is_null);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceAssertNotNull: reduce_assert_not_null(&self, object: V<Object>, frame_state: OptionalV<EagerFrameState>, type_: ValueType, trap_id: TrapId) -> V<Object> = Self::reduce_assert_not_null);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceAssertNotNull: reduce_assert_not_null(&self, object: V<Object>, frame_state: OptionalV<EagerFrameState>, type_: ValueType, trap_id: TrapId) -> V<Object> = Self::reduce_assert_not_null);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceRttCanon: reduce_rtt_canon(&self, rtts: V<FixedArray>, type_index: ModuleTypeIndex) -> V<Map> = Self::reduce_rtt_canon);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceRttCanon: reduce_rtt_canon(&self, rtts: V<FixedArray>, type_index: ModuleTypeIndex) -> V<Map> = Self::reduce_rtt_canon);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceWasmTypeCheck: reduce_wasm_type_check(&self, object: V<Object>, rtt: OptionalV<Map>, config: WasmTypeCheckConfig) -> V<Word32> = Self::reduce_wasm_type_check);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceWasmTypeCheck: reduce_wasm_type_check(&self, object: V<Object>, rtt: OptionalV<Map>, config: WasmTypeCheckConfig) -> V<Word32> = Self::reduce_wasm_type_check);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceWasmTypeCast: reduce_wasm_type_cast(&self, object: V<Object>, rtt: OptionalV<Map>, frame_state: OptionalV<EagerFrameState>, config: WasmTypeCheckConfig) -> V<Object> = Self::reduce_wasm_type_cast);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceWasmTypeCast: reduce_wasm_type_cast(&self, object: V<Object>, rtt: OptionalV<Map>, frame_state: OptionalV<EagerFrameState>, config: WasmTypeCheckConfig) -> V<Object> = Self::reduce_wasm_type_cast);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceAnyConvertExtern: reduce_any_convert_extern(&self, object: V<Object>, is_shared: SharedFlag, is_nullable: bool) -> V<Object> = Self::reduce_any_convert_extern);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceAnyConvertExtern: reduce_any_convert_extern(&self, object: V<Object>, is_shared: SharedFlag, is_nullable: bool) -> V<Object> = Self::reduce_any_convert_extern);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceExternConvertAny: reduce_extern_convert_any(&self, object: V<Object>, is_nullable: bool) -> V<Object> = Self::reduce_extern_convert_any);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceExternConvertAny: reduce_extern_convert_any(&self, object: V<Object>, is_nullable: bool) -> V<Object> = Self::reduce_extern_convert_any);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceWasmTypeAnnotation: reduce_wasm_type_annotation(&self, value: V<Object>, type_: ValueType) -> V<Object> = Self::reduce_wasm_type_annotation);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceWasmTypeAnnotation: reduce_wasm_type_annotation(&self, value: V<Object>, type_: ValueType) -> V<Object> = Self::reduce_wasm_type_annotation);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceStructGet: reduce_struct_get(&self, object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>, frame_state: OptionalV<EagerFrameState>, type_: Ptr<StructType>, type_index: ModuleTypeIndex, field_index: i32, is_signed: bool, null_check: CheckForNull, memory_order: optional_2<u8>) -> V<Any> = Self::reduce_struct_get);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceStructGet: reduce_struct_get(&self, object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>, frame_state: OptionalV<EagerFrameState>, type_: Ptr<StructType>, type_index: ModuleTypeIndex, field_index: i32, is_signed: bool, null_check: CheckForNull, memory_order: optional_2<u8>) -> V<Any> = Self::reduce_struct_get);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceStructSet: reduce_struct_set(&self, object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>, value: V<Any>, frame_state: OptionalV<EagerFrameState>, type_: Ptr<StructType>, type_index: ModuleTypeIndex, field_index: i32, null_check: CheckForNull, memory_order: optional_2<u8>, write_barrier: WriteBarrierKind, kind: StructSetOpKind) -> V<None_> = Self::reduce_struct_set);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceStructSet: reduce_struct_set(&self, object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>, value: V<Any>, frame_state: OptionalV<EagerFrameState>, type_: Ptr<StructType>, type_index: ModuleTypeIndex, field_index: i32, null_check: CheckForNull, memory_order: optional_2<u8>, write_barrier: WriteBarrierKind, kind: StructSetOpKind) -> V<None_> = Self::reduce_struct_set);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceStructAtomicRmw: reduce_struct_atomic_rmw(&self, object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>, value: OpIndex, expected: OptionalOpIndex, bin_op: AtomicRMWOpBinOp, type_: Ptr<StructType>, type_index: ModuleTypeIndex, field_index: i32, null_check: CheckForNull, memory_order: AtomicMemoryOrder) -> V<Word> = Self::reduce_struct_atomic_rmw);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceStructAtomicRmw: reduce_struct_atomic_rmw(&self, object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>, value: OpIndex, expected: OptionalOpIndex, bin_op: AtomicRMWOpBinOp, type_: Ptr<StructType>, type_index: ModuleTypeIndex, field_index: i32, null_check: CheckForNull, memory_order: AtomicMemoryOrder) -> V<Word> = Self::reduce_struct_atomic_rmw);

pub trait Asm<T>: Sized {
    unsafe fn asm(&self) -> Ptr<T>;
}

rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceArrayGet: reduce_array_get(&self, array: V<Union<WasmArray, WasmNull>>, index: V<Word32>, array_type: Ptr<ArrayType>, is_signed: bool, memory_order: optional_2<u8>, shared_base: SharedFlag) -> V<Any> = Self::reduce_array_get);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceArrayGet: reduce_array_get(&self, array: V<Union<WasmArray, WasmNull>>, index: V<Word32>, array_type: Ptr<ArrayType>, is_signed: bool, memory_order: optional_2<u8>, shared_base: SharedFlag) -> V<Any> = Self::reduce_array_get);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceArraySet: reduce_array_set(&self, array: V<Union<WasmArray, WasmNull>>, index: V<Word32>, value: V<Any>, element_type: ValueType, is_shared: SharedFlag, memory_order: optional_2<u8>, write_barrier: WriteBarrierKind, kind: ArraySetOpKind) -> V<None_> = Self::reduce_array_set);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceArraySet: reduce_array_set(&self, array: V<Union<WasmArray, WasmNull>>, index: V<Word32>, value: V<Any>, element_type: ValueType, is_shared: SharedFlag, memory_order: optional_2<u8>, write_barrier: WriteBarrierKind, kind: ArraySetOpKind) -> V<None_> = Self::reduce_array_set);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceArrayAtomicRmw: reduce_array_atomic_rmw(&self, array: V<Union<WasmArray, WasmNull>>, index: V<Word32>, value: OpIndex, expected: OptionalOpIndex, bin_op: AtomicRMWOpBinOp, element_type: ValueType, is_shared: SharedFlag, memory_order: AtomicMemoryOrder) -> OpIndex = Self::reduce_array_atomic_rmw);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceArrayAtomicRmw: reduce_array_atomic_rmw(&self, array: V<Union<WasmArray, WasmNull>>, index: V<Word32>, value: OpIndex, expected: OptionalOpIndex, bin_op: AtomicRMWOpBinOp, element_type: ValueType, is_shared: SharedFlag, memory_order: AtomicMemoryOrder) -> OpIndex = Self::reduce_array_atomic_rmw);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceArrayLength: reduce_array_length(&self, array: V<Union<WasmArray, WasmNull>>, frame_state: OptionalV<EagerFrameState>, null_check: CheckForNull, shared_base: SharedFlag) -> V<Word32> = Self::reduce_array_length);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceArrayLength: reduce_array_length(&self, array: V<Union<WasmArray, WasmNull>>, frame_state: OptionalV<EagerFrameState>, null_check: CheckForNull, shared_base: SharedFlag) -> V<Word32> = Self::reduce_array_length);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceWasmAllocateArray: reduce_wasm_allocate_array(&self, rtt: V<Map>, length: V<Word32>, array_type: Ptr<ArrayType>) -> V<WasmArray> = Self::reduce_wasm_allocate_array);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceWasmAllocateArray: reduce_wasm_allocate_array(&self, rtt: V<Map>, length: V<Word32>, array_type: Ptr<ArrayType>) -> V<WasmArray> = Self::reduce_wasm_allocate_array);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceWasmAllocateStruct: reduce_wasm_allocate_struct(&self, rtt: V<Map>, struct_type: Ptr<StructType>, type_index: ModuleTypeIndex) -> V<WasmStruct> = Self::reduce_wasm_allocate_struct);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceWasmAllocateStruct: reduce_wasm_allocate_struct(&self, rtt: V<Map>, struct_type: Ptr<StructType>, type_index: ModuleTypeIndex) -> V<WasmStruct> = Self::reduce_wasm_allocate_struct);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceWasmRefFunc: reduce_wasm_ref_func(&self, wasm_instance: V<WasmTrustedInstanceData>, function_index: u32) -> V<WasmFuncRef> = Self::reduce_wasm_ref_func);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceWasmRefFunc: reduce_wasm_ref_func(&self, wasm_instance: V<WasmTrustedInstanceData>, function_index: u32) -> V<WasmFuncRef> = Self::reduce_wasm_ref_func);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceStringAsWtf16: reduce_string_as_wtf16(&self, string: V<String>) -> V<String> = Self::reduce_string_as_wtf16);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceStringAsWtf16: reduce_string_as_wtf16(&self, string: V<String>) -> V<String> = Self::reduce_string_as_wtf16);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceStringPrepareForGetCodeUnit: reduce_string_prepare_for_get_code_unit(&self, original_string: V<Object>) -> OpIndex = Self::reduce_string_prepare_for_get_code_unit);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceStringPrepareForGetCodeUnit: reduce_string_prepare_for_get_code_unit(&self, original_string: V<Object>) -> OpIndex = Self::reduce_string_prepare_for_get_code_unit);

pub trait Construct_2<Reducer>: Sized {
    unsafe fn construct(&self, reducer: Ptr<Reducer>, likelyness: LabelBaseLikelyness, l: SourceLocation);
}

pub trait Construct<Reducer>: Sized {
    unsafe fn construct(&self, reducer: Ptr<Reducer>, likelyness: LabelBaseLikelyness, l: SourceLocation);
}

pub trait EmitWasmTypeCheckRtt<Next>: Sized {
    unsafe fn emit_wasm_type_check_rtt(
        &self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        early_exit_handler: impl Fn(ConditionWithHint, EarlyExitConfig<Next>) + Copy,
        result_handler: impl Fn(V<Word32>) + Copy,
    );
}

impl
    EmitWasmObjectCheck<
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
        >,
    >
    for WasmLoweringReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
        >,
    >
{
    #[inline(always)]
    unsafe fn emit_wasm_object_check(
        &self,
        map: V<Map>,
        early_exit_handler: impl Fn(
            ConditionWithHint,
            EarlyExitConfig<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >,
        ) + Copy,
    ) {
        WasmLoweringReducer::<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            >,
        >::emit_wasm_object_check(self, map, early_exit_handler)
    }
}

impl EmitWasmObjectCheck<StringEscapeAnalysisReducer> for WasmLoweringReducer<StringEscapeAnalysisReducer> {
    #[inline(always)]
    unsafe fn emit_wasm_object_check(
        &self,
        map: V<Map>,
        early_exit_handler: impl Fn(ConditionWithHint, EarlyExitConfig<StringEscapeAnalysisReducer>) + Copy,
    ) {
        WasmLoweringReducer::<StringEscapeAnalysisReducer>::emit_wasm_object_check(self, map, early_exit_handler)
    }
}

impl
    EmitWasmTypeCheckRtt<
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
        >,
    >
    for WasmLoweringReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
        >,
    >
{
    #[inline(always)]
    unsafe fn emit_wasm_type_check_rtt(
        &self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        early_exit_handler: impl Fn(
            ConditionWithHint,
            EarlyExitConfig<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >,
        ) + Copy,
        result_handler: impl Fn(V<Word32>) + Copy,
    ) {
        WasmLoweringReducer::<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            >,
        >::emit_wasm_type_check_rtt(
            self,
            object,
            rtt,
            config,
            skip_failing_null_check,
            early_exit_handler,
            result_handler,
        )
    }
}

impl EmitWasmTypeCheckRtt<StringEscapeAnalysisReducer> for WasmLoweringReducer<StringEscapeAnalysisReducer> {
    #[inline(always)]
    unsafe fn emit_wasm_type_check_rtt(
        &self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        early_exit_handler: impl Fn(ConditionWithHint, EarlyExitConfig<StringEscapeAnalysisReducer>) + Copy,
        result_handler: impl Fn(V<Word32>) + Copy,
    ) {
        WasmLoweringReducer::<StringEscapeAnalysisReducer>::emit_wasm_type_check_rtt(
            self,
            object,
            rtt,
            config,
            skip_failing_null_check,
            early_exit_handler,
            result_handler,
        )
    }
}

pub trait EmitWasmObjectCheck<Next>: Sized {
    unsafe fn emit_wasm_object_check(
        &self,
        map: V<Map>,
        early_exit_handler: impl Fn(ConditionWithHint, EarlyExitConfig<Next>) + Copy,
    );
}
