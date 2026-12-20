// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/string-escape-analysis-reducer.cc, src/compiler/turboshaft/string-escape-analysis-reducer.h

use crate::lib::iterator::reverse_iterator;
use crate::lib::utility::{PairStringV, pair};
use crate::src::base::iterator::{iterator_range, reversed_iterator_range};
use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::template_meta_programming::list::List1MachineLoweringReducer;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::CreateArgumentsType;
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, EmitProjectionReducer, GraphEmitter, ReducerBase,
    StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::copying_phase::{Analyze, GraphVisitor};
use crate::src::compiler::turboshaft::deopt_data::{
    FrameStateData, FrameStateDataBuilder, FrameStateDataInstr, FrameStateDataIterator,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph, OpIndexIterator};
use crate::src::compiler::turboshaft::index::{Any, AnyFrameState, BlockIndex, OpIndex, V, Word32};
use crate::src::compiler::turboshaft::js_generic_lowering_reducer::JSGenericLoweringReducer;
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, NewConsStringOp, Opcode, Operation, OperationT, StringConcatOp, StringLengthOp,
};
use crate::src::compiler::turboshaft::sidetable::{FixedOpIndexSidetable, SparseOpIndexSideTable};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::copies::base::small_vector::INLINE_SIZE_16;
use crate::src::copies::lib::iterator::ne_op_index_iterator;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMapElidedStringPart, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyBase;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeElidedStringPart;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetElidedStringPart, RawHashSetIteratorStringV,
};

// StringEscapeAnalysisReducer tries to remove string concatenations whose
// results are unused, or used only in FrameStates or in other string concations
// that are themselves unused.
//
// The analysis (StringEscapeAnalyzer::Run) is pretty simple: we iterate the
// graph backwards and mark all inputs of all operations as "escaping", except
// for StringLength and FrameState which don't mark their input as escaping, and
// for StringConcat, which only marks its inputs as escaping if it is itself
// marked as escaping.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEscapeAnalyzer {
    pub graph: *const Graph,
    pub zone: *mut Zone,
    /// {escaping_operations_and_frame_states_to_recreate} is used for 2 things:
    ///   - For FrameState OpIndex, if the stored value is `true`, then the reducer
    ///     should later reconstruct this FrameState (because it either contains an
    ///     elided StringConcat, or because it's the parent of such a FrameState).
    ///   - For other OpIndex, if the value stored is `true`, then the value is
    ///     definitely escaping, and should not be elided (and its inputs shouldn't
    ///     be elided either, etc.).
    /// This could easily be split in 2 variables, but it saves space to use a
    /// single variable for this.
    pub escaping_operations_and_frame_states_to_reconstruct: FixedOpIndexSidetable<bool>,
    /// When we visit a StringConcat for the first time and it's not already in
    /// {escaping_operations}, we can't know for sure yet that it will never be
    /// escaping, because of loop phis. So, we store it in
    /// {maybe_non_escaping_string_concats}, which we revisit after having visited
    /// the whole graph, and only after this revisit do we know for sure that
    /// StringConcat that are not in {escaping_operations} do not indeed escape.
    pub maybe_non_escaping_string_concats: ZoneVector<V<String>>,
    pub maybe_to_reconstruct_frame_states: ZoneVector<V<AnyFrameState>>,
    pub max_frame_state_input_count: u32,
}

impl StringEscapeAnalyzer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn new(graph: *const Graph, phase_zone: *mut Zone) -> Self {
        let mut this = Self {
            graph,
            zone: phase_zone,
            escaping_operations_and_frame_states_to_reconstruct: rt::room!(FixedOpIndexSidetable<bool>),
            maybe_non_escaping_string_concats: rt::room!(ZoneVector<V<String>>),
            maybe_to_reconstruct_frame_states: rt::room!(ZoneVector<V<AnyFrameState>>),
            max_frame_state_input_count: 0,
        };
        this.escaping_operations_and_frame_states_to_reconstruct = FixedOpIndexSidetable::<bool>::with_default_value(
            Graph::op_id_count(graph) as usize,
            false,
            this.zone,
            graph,
        );
        this.maybe_non_escaping_string_concats = ZoneVector::<V<String>>::new(phase_zone);
        this.maybe_to_reconstruct_frame_states = ZoneVector::<V<AnyFrameState>>::new(phase_zone);
        this.max_frame_state_input_count = 0;
        this
    }

    #[inline]
    pub unsafe fn is_escaping(this: *const Self, idx: OpIndex) -> bool {
        *FixedOpIndexSidetable::<bool>::index(
            &raw const (*this).escaping_operations_and_frame_states_to_reconstruct,
            idx,
        )
    }

    #[inline]
    pub unsafe fn should_reconstruct_frame_state(this: *mut Self, idx: V<AnyFrameState>) -> bool {
        *FixedOpIndexSidetable::<bool>::index_mut(
            &raw mut (*this).escaping_operations_and_frame_states_to_reconstruct,
            idx.base,
        )
    }

    #[inline]
    pub unsafe fn mark_as_escaping(this: *mut Self, index: OpIndex) {
        *FixedOpIndexSidetable::<bool>::index_mut(
            &raw mut (*this).escaping_operations_and_frame_states_to_reconstruct,
            index,
        ) = true;
    }

    #[inline]
    pub unsafe fn recursive_mark_as_should_reconstruct(this: *mut Self, idx: V<AnyFrameState>) {
        *FixedOpIndexSidetable::<bool>::index_mut(
            &raw mut (*this).escaping_operations_and_frame_states_to_reconstruct,
            idx.base,
        ) = true;
        let mut frame_state = Operation::cast::<FrameStateOp>(Graph::get((*this).graph, idx.base));
        while (*frame_state).inlined {
            let parent = FrameStateOp::parent_frame_state(frame_state);
            *FixedOpIndexSidetable::<bool>::index_mut(
                &raw mut (*this).escaping_operations_and_frame_states_to_reconstruct,
                parent.base,
            ) = true;
            frame_state = Operation::cast::<FrameStateOp>(Graph::get((*this).graph, parent.base));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEscapeAnalysisReducer {
    pub base: JSGenericLoweringReducer,
    pub analyzer: StringEscapeAnalyzer,
    /// Map from input OpIndex of elided strings to the pair of output OpIndex
    /// that are their left and right sides of the concatenation.
    pub elided_strings: ZoneAbslFlatHashMapElidedStringPart,
    /// Mapping from input-graph FrameState to the corresponding deduplicator.
    pub deduplicators: SparseOpIndexSideTable<*mut StringEscapeAnalysisReducerDeduplicator>,
}

impl StringEscapeAnalysisReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JSGenericLoweringReducer::construct(this as *mut JSGenericLoweringReducer);
        (*this).analyzer = StringEscapeAnalyzer::new(
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::input_graph(Self::asm(this)),
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::phase_zone(Self::asm(this)),
        );
        ZoneAbslFlatHashMapElidedStringPart::construct(
            &raw mut (*this).elided_strings,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::phase_zone(Self::asm(this)),
            0,
        );
        SparseOpIndexSideTable::<*mut StringEscapeAnalysisReducerDeduplicator>::construct(
            &raw mut (*this).deduplicators,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::phase_zone(Self::asm(this)),
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::input_graph(Self::asm(this)),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SparseOpIndexSideTable::<*mut StringEscapeAnalysisReducerDeduplicator>::destroy(&raw mut (*this).deduplicators);
        ZoneAbslFlatHashMapElidedStringPart::destroy_string(&raw mut (*this).elided_strings);
        StringEscapeAnalyzer::destroy(&raw mut (*this).analyzer);
        JSGenericLoweringReducer::destroy(this as *mut JSGenericLoweringReducer);
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer
    }

    #[inline]
    pub unsafe fn analyze(this: *mut Self) {
        if V8_FLAGS.turboshaft_string_concat_escape_analysis.to_bool() {
            StringEscapeAnalyzer::run(&raw mut (*this).analyzer);
        }
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_concat(
        this: *mut Self,
        ig_index: V<String>,
        op: *const StringConcatOp,
    ) -> V<String> {
        'no_change: {
            if !V8_FLAGS.turboshaft_string_concat_escape_analysis.to_bool() {
                break 'no_change;
            }
            if StringEscapeAnalyzer::is_escaping(&raw const (*this).analyzer, ig_index.base) {
                break 'no_change;
            }
            // We're eliding this StringConcat.
            let left = Self::get_elided_string_input(this, StringConcatOp::left(op));
            let right = Self::get_elided_string_input(this, StringConcatOp::right(op));
            RawHashSetElidedStringPart::insert_move::<(), ()>(
                &raw mut (*this).elided_strings.base.base.base,
                &mut PairStringV::with_u1(ig_index, pair::<ElidedStringPart, ElidedStringPart>::with_u1(left, right)),
            );
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph_string_concat_assembler_value_numbering_reducer(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            ig_index.base,
            op,
        ))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_cons_string(
        this: *mut Self,
        ig_index: V<String>,
        op: *const NewConsStringOp,
    ) -> V<String> {
        'no_change: {
            if !V8_FLAGS.turboshaft_string_concat_escape_analysis.to_bool() {
                break 'no_change;
            }
            if StringEscapeAnalyzer::is_escaping(&raw const (*this).analyzer, ig_index.base) {
                break 'no_change;
            }
            // We're eliding this NewConsString.
            let left = Self::get_elided_string_input(this, NewConsStringOp::first(op));
            let right = Self::get_elided_string_input(this, NewConsStringOp::second(op));
            RawHashSetElidedStringPart::insert_move::<(), ()>(
                &raw mut (*this).elided_strings.base.base.base,
                &mut PairStringV::with_u1(ig_index, pair::<ElidedStringPart, ElidedStringPart>::with_u1(left, right)),
            );
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph_new_cons_string_assembler_value_numbering_reducer(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            ig_index.base,
            op,
        ))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_frame_state(
        this: *mut Self,
        ig_index: V<AnyFrameState>,
        frame_state: *const FrameStateOp,
    ) -> V<AnyFrameState> {
        'no_change: {
            if !V8_FLAGS.turboshaft_string_concat_escape_analysis.to_bool() {
                break 'no_change;
            }
            if !StringEscapeAnalyzer::should_reconstruct_frame_state(&raw mut (*this).analyzer, ig_index) {
                break 'no_change;
            }
            return Self::build_frame_state(this, frame_state, ig_index.base);
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph_frame_state(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            ig_index.base,
            frame_state,
        ))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_length(
        this: *mut Self,
        ig_index: V<Word32>,
        op: *const StringLengthOp,
    ) -> V<Word32> {
        'no_change: {
            if !V8_FLAGS.turboshaft_string_concat_escape_analysis.to_bool() {
                break 'no_change;
            }
            let input_index = StringLengthOp::string(op);
            let string_concat_input =
                Operation::try_cast::<StringConcatOp, { OperationT::<StringConcatOp>::OPCODE as u8 }>(Graph::get(
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::input_graph(Self::asm(this)),
                    input_index.base,
                ));
            if !string_concat_input.is_null()
                && !StringEscapeAnalyzer::is_escaping(&raw const (*this).analyzer, input_index.base)
            {
                return AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    ReducerBase<
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    GraphVisitor::<WasmLoweringReducer<Self>>::map_to_new_graph_v::<
                        Smi,
                        false,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        StringConcatOp::length(string_concat_input),
                        -1,
                    ),
                );
            } else {
                let new_cons_string_input = Operation::try_cast::<
                    NewConsStringOp,
                    { OperationT::<NewConsStringOp>::OPCODE as u8 },
                >(Graph::get(
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::input_graph(Self::asm(this)),
                    input_index.base,
                ));
                if !new_cons_string_input.is_null()
                    && !StringEscapeAnalyzer::is_escaping(&raw const (*this).analyzer, input_index.base)
                {
                    return GraphVisitor::<WasmLoweringReducer<Self>>::map_to_new_graph_v::<
                        Word32,
                        false,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        NewConsStringOp::length(new_cons_string_input),
                        -1,
                    );
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph_string_length_assembler_value_numbering_reducer(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            ig_index.base,
            op,
        ))
    }

    #[inline]
    pub unsafe fn build_frame_state(
        this: *mut Self,
        input_frame_state: *const FrameStateOp,
        ig_index: OpIndex,
    ) -> V<AnyFrameState> {
        let info = (*(*input_frame_state).data).frame_state_info;
        rt::object!(builder = FrameStateDataBuilder::construct());
        let mut it = FrameStateData::iterator((*input_frame_state).data, FrameStateOp::state_values(input_frame_state));
        let deduplicator: *mut StringEscapeAnalysisReducerDeduplicator = if (*input_frame_state).inlined {
            let parent_ig_index = FrameStateOp::parent_frame_state(input_frame_state);
            FrameStateDataBuilder::add_parent_frame_state(
                builder,
                GraphVisitor::<WasmLoweringReducer<Self>>::map_to_new_graph_v::<
                    AnyFrameState,
                    false,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), parent_ig_index, -1),
            );
            // The parent FrameState could contain dematerialized objects, and the
            // current FrameState could reference those. Also, new IDs created for the
            // current FrameState should not conflict with IDs in the parent frame
            // state. Thus, we need to initialize the current Deduplicator with the
            // one from the parent FrameState.
            StringEscapeAnalysisReducerDeduplicator::clone(
                *SparseOpIndexSideTable::<*mut StringEscapeAnalysisReducerDeduplicator>::index(
                    &raw mut (*this).deduplicators,
                    parent_ig_index.base,
                ),
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::phase_zone(Self::asm(this)),
            )
        } else {
            Zone::make::<StringEscapeAnalysisReducerDeduplicator>(
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::phase_zone(Self::asm(this)),
                StringEscapeAnalysisReducerDeduplicator::new(
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::phase_zone(Self::asm(this)),
                ),
            )
        };
        *SparseOpIndexSideTable::<*mut StringEscapeAnalysisReducerDeduplicator>::index(
            &raw mut (*this).deduplicators,
            ig_index,
        ) = deduplicator;
        // Closure
        Self::build_frame_state_input(this, builder, &raw mut it, deduplicator);
        // Parameters
        let mut i: i32 = 0;
        while i < FrameStateInfo::parameter_count(info) as i32 {
            Self::build_frame_state_input(this, builder, &raw mut it, deduplicator);
            i += 1;
        }
        // Context
        Self::build_frame_state_input(this, builder, &raw mut it, deduplicator);
        // Registers/locals
        let mut i: i32 = 0;
        while i < FrameStateInfo::local_count(info) {
            Self::build_frame_state_input(this, builder, &raw mut it, deduplicator);
            i += 1;
        }
        // Accumulator
        let mut i: i32 = 0;
        while i < FrameStateInfo::stack_count(info) {
            Self::build_frame_state_input(this, builder, &raw mut it, deduplicator);
            i += 1;
        }
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::frame_state::<
            AnyFrameState,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            FrameStateDataBuilder::inputs(builder),
            FrameStateDataBuilder::inlined(builder),
            FrameStateDataBuilder::allocate_frame_state_data(
                builder,
                info,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)),
            ),
        )
    }

    #[inline]
    pub unsafe fn build_frame_state_input(
        this: *mut Self,
        builder: *mut FrameStateDataBuilder,
        it: *mut FrameStateDataIterator,
        deduplicator: *mut StringEscapeAnalysisReducerDeduplicator,
    ) {
        match FrameStateDataIterator::current_instr(it) {
            FrameStateDataInstr::Input => {
                let mut type_ = MachineType::new();
                let mut input = OpIndex::new();
                FrameStateDataIterator::consume_input(it, &raw mut type_, &raw mut input);
                if RawHashSetElidedStringPart::contains::<V<String>, MapSlotTypeElidedStringPart, FlatHashMapPolicyBase>(
                    &raw const (*this).elided_strings.base.base.base,
                    &V::<String>::from_op_index(input),
                ) {
                    Self::build_maybe_elided_string(
                        this,
                        builder,
                        ElidedStringPart::elided(V::<String>::from_op_index(input)),
                        deduplicator,
                    );
                } else {
                    FrameStateDataBuilder::add_input(
                        builder,
                        type_,
                        GraphVisitor::<WasmLoweringReducer<Self>>::map_to_new_graph_op_index_op_index::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), input, -1),
                    );
                }
            }
            FrameStateDataInstr::DematerializedObject => {
                let mut old_id: u32 = 0;
                let mut field_count: u32 = 0;
                FrameStateDataIterator::consume_dematerialized_object(it, &raw mut old_id, &raw mut field_count);
                FrameStateDataBuilder::add_dematerialized_object(builder, old_id, field_count);
                let mut i: u32 = 0;
                while i < field_count {
                    Self::build_frame_state_input(this, builder, it, deduplicator);
                    i += 1;
                }
            }
            FrameStateDataInstr::DematerializedObjectReference => {
                let mut old_id: u32 = 0;
                FrameStateDataIterator::consume_dematerialized_object_reference(it, &raw mut old_id);
                FrameStateDataBuilder::add_dematerialized_object_reference(builder, old_id);
            }
            FrameStateDataInstr::ArgumentsElements => {
                let mut type_ = CreateArgumentsType::MappedArguments;
                FrameStateDataIterator::consume_arguments_elements(it, &raw mut type_);
                FrameStateDataBuilder::add_arguments_elements(builder, type_);
            }
            FrameStateDataInstr::ArgumentsLength => {
                FrameStateDataIterator::consume_arguments_length(it);
                FrameStateDataBuilder::add_arguments_length(builder);
            }
            FrameStateDataInstr::RestLength => {
                FrameStateDataIterator::consume_rest_length(it);
                FrameStateDataBuilder::add_rest_length(builder);
            }
            FrameStateDataInstr::UnusedRegister => {
                FrameStateDataIterator::consume_unused_register(it);
                FrameStateDataBuilder::add_unused_register(builder);
            }
            FrameStateDataInstr::DematerializedStringConcat
            | FrameStateDataInstr::DematerializedStringConcatReference => {
                // StringConcat should not have been escaped before this point.
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn build_maybe_elided_string(
        this: *mut Self,
        builder: *mut FrameStateDataBuilder,
        maybe_elided: ElidedStringPart,
        deduplicator: *mut StringEscapeAnalysisReducerDeduplicator,
    ) {
        if maybe_elided.is_elided() {
            let dup_id = StringEscapeAnalysisReducerDeduplicator::get_duplicated_id_for_elided_string(
                deduplicator,
                maybe_elided,
            );
            if dup_id.duplicated {
                // For performance reasons, we de-duplicate repeated StringConcat inputs
                // in the FrameState. Unlike for elided objects, deduplication has no
                // impact on correctness.
                FrameStateDataBuilder::add_dematerialized_string_concat_reference(builder, dup_id.id);
                return;
            }
            FrameStateDataBuilder::add_dematerialized_string_concat(builder, dup_id.id);
            let inputs = *raw_hash_map::<RawHashSetElidedStringPart>::at_mut::<
                V<String>,
                pair<ElidedStringPart, ElidedStringPart>,
                RawHashSetIteratorStringV,
                FlatHashMapPolicyBase,
                (),
                (),
                V<String>,
            >(&raw mut (*this).elided_strings.base.base, &maybe_elided.ig_index());
            Self::build_maybe_elided_string(this, builder, inputs.first, deduplicator);
            Self::build_maybe_elided_string(this, builder, inputs.second, deduplicator);
        } else {
            FrameStateDataBuilder::add_input(builder, MachineType::AnyTagged(), maybe_elided.og_index().base);
        }
    }

    #[inline]
    pub unsafe fn get_elided_string_input(this: *mut Self, ig_index: V<String>) -> ElidedStringPart {
        if RawHashSetElidedStringPart::contains::<V<String>, MapSlotTypeElidedStringPart, FlatHashMapPolicyBase>(
            &raw const (*this).elided_strings.base.base.base,
            &raw const ig_index,
        ) {
            ElidedStringPart::elided(ig_index)
        } else {
            ElidedStringPart::not_elided(GraphVisitor::<WasmLoweringReducer<Self>>::map_to_new_graph_v::<
                String,
                false,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ig_index, -1
            ))
        }
    }
}

rt::forward!(StringEscapeAnalysisReducer as Construct<(), (), (), (), (), (), (), (), (), ()>: construct(this: *mut Self) = Self::construct);
rt::forward!(StringEscapeAnalysisReducer as Destroy: destroy(this: *mut Self) = Self::destroy);

/// ElidedStringPart is an input of a StringConcat that is getting elided. It
/// could be either a regular String that appears in the output graph
/// (NotElided), or another StringConcat that got elided as well (Elided).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElidedStringPart {
    pub data: ElidedStringPartUnion,
    pub kind: ElidedStringPartKind,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ElidedStringPartKind {
    NotElided,
    Elided,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElidedStringPartUnion {
    pub og_index: V<String>,
}

impl ElidedStringPartUnion {
    #[inline(always)]
    pub unsafe fn ig_index(&self) -> *mut V<String> { &raw const self.og_index as *mut V<String> }
}

impl ElidedStringPart {
    #[inline]
    pub unsafe fn elided(ig_index: V<String>) -> Self { Self::new(ElidedStringPartKind::Elided, ig_index) }

    #[inline]
    pub unsafe fn not_elided(og_index: V<String>) -> Self { Self::new(ElidedStringPartKind::NotElided, og_index) }

    #[inline]
    pub unsafe fn is_elided(self) -> bool { matches!(self.kind, ElidedStringPartKind::Elided) }

    #[inline]
    pub unsafe fn og_index(self) -> V<String> { self.data.og_index }

    #[inline]
    pub unsafe fn ig_index(mut self) -> V<String> { *self.data.ig_index() }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        if self.kind != other.kind {
            return false;
        }
        match self.kind {
            ElidedStringPartKind::Elided => self.ig_index().base.eq(other.ig_index().base),
            ElidedStringPartKind::NotElided => self.og_index().base.eq(other.og_index().base),
        }
    }

    #[inline]
    pub unsafe fn new(kind: ElidedStringPartKind, index: V<String>) -> Self {
        Self {
            data: {
                let mut v = rt::room!(ElidedStringPartUnion);
                v.og_index = index;
                v
            },
            kind,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEscapeAnalysisReducerDeduplicator {
    /// TODO(dmercadier): consider using a linked list for {string_ids} so that
    /// we don't ever need to clone it.
    pub string_ids: ZoneVector<ElidedStringPart>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEscapeAnalysisReducerDeduplicatorDuplicatedId {
    pub id: u32,
    pub duplicated: bool,
}

impl StringEscapeAnalysisReducerDeduplicator {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { string_ids: ZoneVector::<ElidedStringPart>::new(zone) } }

    #[inline]
    pub unsafe fn get_duplicated_id_for_elided_string(
        this: *mut Self,
        index: ElidedStringPart,
    ) -> StringEscapeAnalysisReducerDeduplicatorDuplicatedId {
        // TODO(dmercadier): do better than a linear search here.
        let mut id: u32 = 0;
        while (id as usize) < ZoneVector::<ElidedStringPart>::size(&raw const (*this).string_ids) {
            if (*ZoneVector::<ElidedStringPart>::index_mut(&raw mut (*this).string_ids, id as usize)).eq(index) {
                return StringEscapeAnalysisReducerDeduplicatorDuplicatedId { id, duplicated: true };
            }
            id = id.wrapping_add(1);
        }
        let new_id = ZoneVector::<ElidedStringPart>::size(&raw const (*this).string_ids) as u32;
        ZoneVector::<ElidedStringPart>::push_back_copy(&raw mut (*this).string_ids, &raw const index);
        StringEscapeAnalysisReducerDeduplicatorDuplicatedId { id: new_id, duplicated: false }
    }

    #[inline]
    pub unsafe fn clone(this: *const Self, zone: *mut Zone) -> *mut Self {
        Zone::make_string_escape_analysis_reducer_deduplicator(zone, &raw const (*this).string_ids)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, string_ids: *const ZoneVector<ElidedStringPart>) {
        ZoneVector::<ElidedStringPart>::construct_copy(&raw mut (*this).string_ids, string_ids);
    }
}

rt::forward!(StringEscapeAnalysisReducer as Analyze<()>: analyze(this: *mut Self) = Self::analyze);

pub unsafe fn is_string_concatenation(op: *const Operation) -> bool {
    Operation::is::<{ OperationT::<StringConcatOp>::OPCODE as u8 }>(op)
        || Operation::is::<{ OperationT::<NewConsStringOp>::OPCODE as u8 }>(op)
}

impl StringEscapeAnalyzer {
    pub unsafe fn run(this: *mut Self) {
        let mut processed = Graph::block_count((*this).graph);
        while processed > 0 {
            let block_index = BlockIndex::with_id(processed - 1);
            let block = Graph::get_block_index((*this).graph, block_index);
            Self::process_block(this, block);
            processed -= 1;
        }
        // Because of loop phis, some StringConcat could now be escaping even though
        // they weren't escaping on first use.
        Self::reprocess_string_concats(this);
        // Now that we know for a fact which StringConcat will be elided, we can
        // compute which FrameStates will need to be reconstructed in the reducer.
        Self::compute_frame_states_to_reconstruct(this);
    }

    pub unsafe fn mark_next_frame_state_input_as_escaping(this: *mut Self, it: *mut FrameStateDataIterator) {
        match FrameStateDataIterator::current_instr(it) {
            FrameStateDataInstr::Input => {
                let mut type_ = MachineType::new();
                let mut input = OpIndex::new();
                FrameStateDataIterator::consume_input(it, &raw mut type_, &raw mut input);
                Self::mark_as_escaping(this, input);
            }
            FrameStateDataInstr::ArgumentsElements
            | FrameStateDataInstr::ArgumentsLength
            | FrameStateDataInstr::RestLength
            | FrameStateDataInstr::DematerializedObjectReference
            | FrameStateDataInstr::DematerializedObject
            | FrameStateDataInstr::DematerializedStringConcat
            | FrameStateDataInstr::DematerializedStringConcatReference
            | FrameStateDataInstr::UnusedRegister => {}
        }
    }

    pub unsafe fn process_frame_state(this: *mut Self, index: V<AnyFrameState>, framestate: *const FrameStateOp) {
        (*this).max_frame_state_input_count =
            (*this).max_frame_state_input_count.max((*framestate).base.base.input_count as u32);
        let range = OperationT::<FrameStateOp>::inputs_2(framestate as *const OperationT<FrameStateOp>);
        for at_1 in rt::each(range.begin(), range.end()) {
            let input_idx = V::<Any>::from_op_index(*at_1);
            if is_string_concatenation(Graph::get((*this).graph, input_idx.base)) {
                // This FrameState has a StringConcat as input, so we might need to
                // recreate it in the reducer.
                ZoneVector::<V<AnyFrameState>>::push_back_copy(
                    &raw mut (*this).maybe_to_reconstruct_frame_states,
                    &raw const index,
                );
                break;
            }
        }
        // We need to mark the Function and the Receiver as escaping. See
        // https://crbug.com/40059369.
        let mut it = FrameStateData::iterator((*framestate).data, FrameStateOp::state_values(framestate));
        // Function
        Self::mark_next_frame_state_input_as_escaping(this, &raw mut it);
        // 1st parameter = receiver
        Self::mark_next_frame_state_input_as_escaping(this, &raw mut it);
        // Other FrameState uses are not considered as escaping.
    }

    pub unsafe fn process_block(this: *mut Self, block: *const Block) {
        let range = reversed_iterator_range::<*const iterator_range<OpIndexIterator>, OpIndexIterator>(
            &Graph::operation_indices((*this).graph, block),
        );
        let mut begin = iterator_range::<reverse_iterator<OpIndexIterator>>::begin_2(&raw const range);
        let end = iterator_range::<reverse_iterator<OpIndexIterator>>::end_2(&raw const range);
        while ne_op_index_iterator(begin, end) {
            let index = V::<Any>::from_op_index(begin.deref());
            let op = Graph::get((*this).graph, index.base);
            match (*op).opcode {
                Opcode::FrameState => {
                    Self::process_frame_state(
                        this,
                        V::<AnyFrameState>::cast::<Any>(index),
                        Operation::cast::<FrameStateOp>(op),
                    );
                }
                Opcode::StringConcat | Opcode::NewConsString => {
                    // The inputs of a StringConcat are only escaping if the StringConcat
                    // itself is already escaping itself.
                    if Self::is_escaping(this, index.base) {
                        Self::mark_all_inputs_as_escaping(this, op);
                    } else {
                        ZoneVector::<V<String>>::push_back(
                            &raw mut (*this).maybe_non_escaping_string_concats,
                            &mut V::<String>::cast::<Any>(index),
                        );
                    }
                }
                Opcode::StringLength => {
                    // The first input to StringConcat is the length of the result, which
                    // means that StringLength won't prevent eliding StringConcat:
                    // StringLength(StringConcat(len, left, rigth)) == len
                }
                _ => {
                    // By default, all uses are considered as escaping their inputs.
                    Self::mark_all_inputs_as_escaping(this, op);
                }
            }
            reverse_iterator::<OpIndexIterator>::inc_2(&raw mut begin);
        }
    }

    pub unsafe fn mark_all_inputs_as_escaping(this: *mut Self, op: *const Operation) {
        let range = Operation::inputs(op);
        for at_1 in rt::each(range.begin(), range.end()) {
            let input = V::<Any>::from_op_index(*at_1);
            if !Operation::is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>(Graph::get((*this).graph, input.base)) {
                Self::mark_as_escaping(this, input.base);
            }
        }
    }

    pub unsafe fn recursively_mark_all_string_concat_inputs_as_escaping(this: *mut Self, concat: *const Operation) {
        rt::object!(
            SmallVector<*const Operation, 16>,
            to_mark = <SmallVector<*const Operation, 16>>::construct::<{ INLINE_SIZE_16 }>()
        );
        <SmallVector<*const Operation, 16>>::push_back(to_mark, concat);
        while !<SmallVector<*const Operation, 16>>::empty(to_mark) {
            let curr = *<SmallVector<*const Operation, 16>>::back_mut(to_mark);
            <SmallVector<*const Operation, 16>>::pop_back(to_mark, 1);
            let range = Operation::inputs(curr);
            for at_1 in rt::each(range.begin(), range.end()) {
                let input_index = V::<Any>::from_op_index(*at_1);
                let input = Graph::get((*this).graph, input_index.base);
                if is_string_concatenation(input) && !Self::is_escaping(this, input_index.base) {
                    Self::mark_as_escaping(this, input_index.base);
                    <SmallVector<*const Operation, 16>>::push_back(to_mark, input);
                }
            }
        }
    }

    pub unsafe fn reprocess_string_concats(this: *mut Self) {
        let max_op_input_count = u16::MAX as u32;
        if ZoneVector::<V<String>>::size(&raw const (*this).maybe_non_escaping_string_concats)
            .wrapping_add((*this).max_frame_state_input_count as usize)
            > max_op_input_count as usize
        {
            // There is a risk that in order to elide some StringConcat, we end up
            // needing more inputs for a FrameState than the maximum number of possible
            // inputs. Note that this is a bit of an overapproximation, but it should
            // still happen very rarely since it would require a huge function with
            // thousand of local variables and/or parameters. When this happens, we mark
            // all operations as "escaping", so that the reducer doesn't try to elide
            // anything.
            for index in rt::values(
                ZoneVector::<V<String>>::begin_mut(&raw mut (*this).maybe_non_escaping_string_concats),
                ZoneVector::<V<String>>::end_mut(&raw mut (*this).maybe_non_escaping_string_concats),
            ) {
                Self::mark_as_escaping(this, index.base);
            }
            return;
        }
        for index in rt::values(
            ZoneVector::<V<String>>::begin_mut(&raw mut (*this).maybe_non_escaping_string_concats),
            ZoneVector::<V<String>>::end_mut(&raw mut (*this).maybe_non_escaping_string_concats),
        ) {
            if Self::is_escaping(this, index.base) {
                Self::recursively_mark_all_string_concat_inputs_as_escaping(
                    this,
                    Graph::get((*this).graph, index.base),
                );
            }
        }
    }

    pub unsafe fn compute_frame_states_to_reconstruct(this: *mut Self) {
        for frame_state_idx in rt::values(
            ZoneVector::<V<AnyFrameState>>::begin_mut(&raw mut (*this).maybe_to_reconstruct_frame_states),
            ZoneVector::<V<AnyFrameState>>::end_mut(&raw mut (*this).maybe_to_reconstruct_frame_states),
        ) {
            let frame_state = Operation::cast::<FrameStateOp>(Graph::get((*this).graph, frame_state_idx.base));
            let range = OperationT::<FrameStateOp>::inputs_2(frame_state as *const OperationT<FrameStateOp>);
            for at_2 in rt::each(range.begin(), range.end()) {
                let input = V::<Any>::from_op_index(*at_2);
                if is_string_concatenation(Graph::get((*this).graph, input.base))
                    && !Self::is_escaping(this, input.base)
                {
                    Self::recursive_mark_as_should_reconstruct(this, frame_state_idx);
                    break;
                }
            }
        }
    }
}
