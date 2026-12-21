// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/string-escape-analysis-reducer.cc, src/compiler/turboshaft/string-escape-analysis-reducer.h

use crate::lib::utility::{PairStringV, pair};
use crate::src::base::iterator::{iterator_range, reversed_iterator_range};
use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::template_meta_programming::list::List1MachineLoweringReducer;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::CreateArgumentsType;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::deopt_data::{FrameStateDataBuilder, FrameStateDataInstr, FrameStateDataIterator};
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
use crate::src::copies::lib::iterator::ne_op_index_iterator;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::string::String;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMapElidedStringPart, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeElidedStringPart;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetElidedStringPart;
use rt::{Place as _, Ptr, Text as _};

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
    pub graph: Ptr<Graph>,
    pub zone: Ptr<Zone>,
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
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn new(graph: Ptr<Graph>, phase_zone: Ptr<Zone>) -> Self {
        let mut this = Self {
            graph,
            zone: phase_zone,
            escaping_operations_and_frame_states_to_reconstruct: rt::room!(FixedOpIndexSidetable<bool>),
            maybe_non_escaping_string_concats: rt::room!(ZoneVector<V<String>>),
            maybe_to_reconstruct_frame_states: rt::room!(ZoneVector<V<AnyFrameState>>),
            max_frame_state_input_count: 0,
        };
        this.escaping_operations_and_frame_states_to_reconstruct =
            FixedOpIndexSidetable::with_default_value(graph.op_id_count() as usize, false, this.zone, graph);
        this.maybe_non_escaping_string_concats = ZoneVector::<V<String>>::new(phase_zone);
        this.maybe_to_reconstruct_frame_states = ZoneVector::<V<AnyFrameState>>::new(phase_zone);
        this.max_frame_state_input_count = 0;
        this
    }

    #[inline]
    // DCHECK(!graph.Get(idx).Is<FrameStateOp>());
    pub unsafe fn is_escaping(&self, idx: OpIndex) -> bool {
        *self.escaping_operations_and_frame_states_to_reconstruct.index(idx)
    }

    #[inline]
    pub unsafe fn should_reconstruct_frame_state(&self, idx: V<AnyFrameState>) -> bool {
        *self.escaping_operations_and_frame_states_to_reconstruct.index_mut(idx.base)
    }

    #[inline]
    pub unsafe fn mark_as_escaping(&self, index: OpIndex) {
        // DCHECK(!graph.Get(index).Is<FrameStateOp>());
        *self.escaping_operations_and_frame_states_to_reconstruct.index_mut(index).m() = true;
    }

    #[inline]
    pub unsafe fn recursive_mark_as_should_reconstruct(&self, idx: V<AnyFrameState>) {
        *self.escaping_operations_and_frame_states_to_reconstruct.index_mut(idx.base).m() = true;
        let mut frame_state = (*self.graph.get(idx.base)).cast::<FrameStateOp>();
        while frame_state.inlined {
            let parent = frame_state.parent_frame_state();
            *self.escaping_operations_and_frame_states_to_reconstruct.index_mut(parent.base).m() = true;
            frame_state = (*self.graph.get(parent.base)).cast::<FrameStateOp>();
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
    pub deduplicators: SparseOpIndexSideTable<Ptr<StringEscapeAnalysisReducerDeduplicator>>,
}

rt::derives!(StringEscapeAnalysisReducer, base: JSGenericLoweringReducer);

impl StringEscapeAnalysisReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        JSGenericLoweringReducer::construct(self);
        self.m().analyzer = StringEscapeAnalyzer::new(self.asm().input_graph(), self.asm().phase_zone());
        self.elided_strings.construct(self.asm().phase_zone(), 0);
        self.deduplicators.construct(self.asm().phase_zone(), self.asm().input_graph());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.deduplicators.destroy();
        self.elided_strings.destroy_3();
        self.analyzer.destroy();
        JSGenericLoweringReducer::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn analyze(&self) {
        if V8_FLAGS.turboshaft_string_concat_escape_analysis.to_value() {
            self.analyzer.run();
        }
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_concat(&self, ig_index: V<String>, op: Ptr<StringConcatOp>) -> V<String> {
        'no_change: {
            if !V8_FLAGS.turboshaft_string_concat_escape_analysis.to_value() {
                break 'no_change;
            }
            if self.analyzer.is_escaping(ig_index.base) {
                break 'no_change;
            }
            // We're eliding this StringConcat.
            let left = self.get_elided_string_input(op.left());
            let right = self.get_elided_string_input(op.right());
            RawHashSetElidedStringPart::insert_move::<MapSlotTypeElidedStringPart>(
                &self.elided_strings,
                Ptr::to(&mut PairStringV::with_u1(ig_index, pair::with_u1(left, right))),
            );
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph_string_concat::<()>(self, ig_index.base, op))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_cons_string(
        &self,
        ig_index: V<String>,
        op: Ptr<NewConsStringOp>,
    ) -> V<String> {
        'no_change: {
            if !V8_FLAGS.turboshaft_string_concat_escape_analysis.to_value() {
                break 'no_change;
            }
            if self.analyzer.is_escaping(ig_index.base) {
                break 'no_change;
            }
            // We're eliding this NewConsString.
            let left = self.get_elided_string_input(op.first());
            let right = self.get_elided_string_input(op.second());
            RawHashSetElidedStringPart::insert_move::<MapSlotTypeElidedStringPart>(
                &self.elided_strings,
                Ptr::to(&mut PairStringV::with_u1(ig_index, pair::with_u1(left, right))),
            );
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph_new_cons_string::<()>(self, ig_index.base, op))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_frame_state(
        &self,
        ig_index: V<AnyFrameState>,
        frame_state: Ptr<FrameStateOp>,
    ) -> V<AnyFrameState> {
        'no_change: {
            if !V8_FLAGS.turboshaft_string_concat_escape_analysis.to_value() {
                break 'no_change;
            }
            if !self.analyzer.should_reconstruct_frame_state(ig_index) {
                break 'no_change;
            }
            return self.build_frame_state(frame_state, ig_index.base);
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph_frame_state::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
            (),
        >(self, ig_index.base, frame_state))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_length(&self, ig_index: V<Word32>, op: Ptr<StringLengthOp>) -> V<Word32> {
        'no_change: {
            if !V8_FLAGS.turboshaft_string_concat_escape_analysis.to_value() {
                break 'no_change;
            }
            let input_index = op.string();
            let string_concat_input = self
                .asm()
                .input_graph()
                .get(input_index.base)
                .try_cast::<StringConcatOp, { OperationT::<StringConcatOp>::OPCODE as u8 }>();
            if !string_concat_input.is_null() && !self.analyzer.is_escaping(input_index.base) {
                return rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .untag_smi(
                    rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoweringReducer<Self>>)
                        .map_to_new_graph_v::<false, _, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(
                        string_concat_input.length(),
                        -1,
                    ),
                );
            } else {
                let new_cons_string_input = self
                    .asm()
                    .input_graph()
                    .get(input_index.base)
                    .try_cast::<NewConsStringOp, { OperationT::<NewConsStringOp>::OPCODE as u8 }>();
                if !new_cons_string_input.is_null() && !self.analyzer.is_escaping(input_index.base) {
                    return rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoweringReducer<Self>>)
                        .map_to_new_graph_v::<false, _, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(
                        new_cons_string_input.length(),
                        -1,
                    );
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph_string_length::<()>(self, ig_index.base, op))
    }

    #[inline]
    pub unsafe fn build_frame_state(
        &self,
        input_frame_state: Ptr<FrameStateOp>,
        ig_index: OpIndex,
    ) -> V<AnyFrameState> {
        // DCHECK(v8_flags.turboshaft_string_concat_escape_analysis);
        let info = input_frame_state.data.frame_state_info;
        rt::object!(builder = FrameStateDataBuilder::construct());
        let mut it = input_frame_state.data.iterator(input_frame_state.state_values());
        let deduplicator: Ptr<StringEscapeAnalysisReducerDeduplicator> = if input_frame_state.inlined {
            let parent_ig_index = input_frame_state.parent_frame_state();
            builder.add_parent_frame_state(
                rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoweringReducer<Self>>)
                    .map_to_new_graph_v::<false, _, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(
                    parent_ig_index,
                    -1,
                ),
            );
            // The parent FrameState could contain dematerialized objects, and the
            // current FrameState could reference those. Also, new IDs created for the
            // current FrameState should not conflict with IDs in the parent frame
            // state. Thus, we need to initialize the current Deduplicator with the
            // one from the parent FrameState.
            // DCHECK(analyzer.should_reconstruct_frame_state(parent_ig_index));
            (**self.deduplicators.index(parent_ig_index.base)).clone(self.asm().phase_zone())
        } else {
            self.asm().phase_zone().make(StringEscapeAnalysisReducerDeduplicator::new(self.asm().phase_zone()))
        };
        *self.deduplicators.index(ig_index).m() = deduplicator;
        // Closure
        self.build_frame_state_input(builder, it.p(), deduplicator);
        // Parameters
        let mut i: i32 = 0;
        while i < info.parameter_count() as i32 {
            self.build_frame_state_input(builder, it.p(), deduplicator);
            i += 1;
        }
        // Context
        self.build_frame_state_input(builder, it.p(), deduplicator);
        // Registers/locals
        let mut i: i32 = 0;
        while i < info.local_count() {
            self.build_frame_state_input(builder, it.p(), deduplicator);
            i += 1;
        }
        // Accumulator
        let mut i: i32 = 0;
        while i < info.stack_count() {
            self.build_frame_state_input(builder, it.p(), deduplicator);
            i += 1;
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .frame_state(
                builder.inputs(),
                builder.inlined(),
                builder.allocate_frame_state_data(info, self.asm().graph_zone()),
            )
    }

    #[inline]
    pub unsafe fn build_frame_state_input(
        &self,
        builder: Ptr<FrameStateDataBuilder>,
        it: Ptr<FrameStateDataIterator>,
        deduplicator: Ptr<StringEscapeAnalysisReducerDeduplicator>,
    ) {
        match it.current_instr() {
            FrameStateDataInstr::Input => {
                let mut type_ = MachineType::new();
                let mut input = OpIndex::new();
                it.consume_input(type_.p(), input.p());
                if RawHashSetElidedStringPart::contains::<V<String>, MapSlotTypeElidedStringPart>(
                    &self.elided_strings,
                    Ptr::to(&mut V::<String>::from_op_index(input)),
                ) {
                    // DCHECK(type.is_tagged());
                    self.build_maybe_elided_string(
                        builder,
                        ElidedStringPart::elided(V::from_op_index(input)),
                        deduplicator,
                    );
                } else {
                    builder.add_input(type_, rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoweringReducer<Self>>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(input, -1));
                }
            }
            FrameStateDataInstr::DematerializedObject => {
                let mut old_id: u32 = 0;
                let mut field_count: u32 = 0;
                it.consume_dematerialized_object(old_id.p(), field_count.p());
                builder.add_dematerialized_object(old_id, field_count);
                let mut i: u32 = 0;
                while i < field_count {
                    self.build_frame_state_input(builder, it, deduplicator);
                    i += 1;
                }
            }
            FrameStateDataInstr::DematerializedObjectReference => {
                let mut old_id: u32 = 0;
                it.consume_dematerialized_object_reference(old_id.p());
                builder.add_dematerialized_object_reference(old_id);
            }
            FrameStateDataInstr::ArgumentsElements => {
                let mut type_ = CreateArgumentsType::MappedArguments;
                it.consume_arguments_elements(type_.p());
                builder.add_arguments_elements(type_);
            }
            FrameStateDataInstr::ArgumentsLength => {
                it.consume_arguments_length();
                builder.add_arguments_length();
            }
            FrameStateDataInstr::RestLength => {
                it.consume_rest_length();
                builder.add_rest_length();
            }
            FrameStateDataInstr::UnusedRegister => {
                it.consume_unused_register();
                builder.add_unused_register();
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
        &self,
        builder: Ptr<FrameStateDataBuilder>,
        maybe_elided: ElidedStringPart,
        deduplicator: Ptr<StringEscapeAnalysisReducerDeduplicator>,
    ) {
        if maybe_elided.is_elided() {
            let dup_id = deduplicator.get_duplicated_id_for_elided_string(maybe_elided);
            if dup_id.duplicated {
                // For performance reasons, we de-duplicate repeated StringConcat inputs
                // in the FrameState. Unlike for elided objects, deduplication has no
                // impact on correctness.
                builder.add_dematerialized_string_concat_reference(dup_id.id);
                return;
            }
            builder.add_dematerialized_string_concat(dup_id.id);
            let inputs = *raw_hash_map::<RawHashSetElidedStringPart>::at_mut::<V<String>>(
                &self.elided_strings,
                Ptr::to(&mut maybe_elided.ig_index()),
            );
            self.build_maybe_elided_string(builder, inputs.first, deduplicator);
            self.build_maybe_elided_string(builder, inputs.second, deduplicator);
        } else {
            builder.add_input(MachineType::AnyTagged(), maybe_elided.og_index().base);
        }
    }

    #[inline]
    pub unsafe fn get_elided_string_input(&self, ig_index: V<String>) -> ElidedStringPart {
        if RawHashSetElidedStringPart::contains::<V<String>, MapSlotTypeElidedStringPart>(
            &self.elided_strings,
            ig_index.p(),
        ) {
            ElidedStringPart::elided(ig_index)
        } else {
            ElidedStringPart::not_elided(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoweringReducer<Self>>).map_to_new_graph_v::<false, _, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(ig_index, -1))
        }
    }
}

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
    pub unsafe fn ig_index(&self) -> Ptr<V<String>> { Ptr::new(&raw const self.og_index as *mut V<String>) }
}

impl ElidedStringPart {
    #[inline]
    pub unsafe fn elided(ig_index: V<String>) -> Self { Self::new(ElidedStringPartKind::Elided, ig_index) }

    #[inline]
    pub unsafe fn not_elided(og_index: V<String>) -> Self { Self::new(ElidedStringPartKind::NotElided, og_index) }

    #[inline]
    pub unsafe fn is_elided(self) -> bool { matches!(self.kind, ElidedStringPartKind::Elided) }

    #[inline]
    // DCHECK_EQ(kind, Kind::NotElided);
    pub unsafe fn og_index(self) -> V<String> { self.data.og_index }

    #[inline]
    // DCHECK_EQ(kind, Kind::Elided);
    pub unsafe fn ig_index(self) -> V<String> { *self.data.ig_index() }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        if self.kind != other.kind {
            return false;
        }
        match self.kind {
            ElidedStringPartKind::Elided => self.ig_index().eq(other.ig_index().base),
            ElidedStringPartKind::NotElided => self.og_index().eq(other.og_index().base),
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
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { string_ids: ZoneVector::new(zone) } }

    #[inline]
    pub unsafe fn get_duplicated_id_for_elided_string(
        &self,
        index: ElidedStringPart,
    ) -> StringEscapeAnalysisReducerDeduplicatorDuplicatedId {
        // TODO(dmercadier): do better than a linear search here.
        let mut id: u32 = 0;
        while (id as usize) < self.string_ids.size() {
            if (*self.string_ids.index_mut(id as usize)).eq(index) {
                return StringEscapeAnalysisReducerDeduplicatorDuplicatedId { id, duplicated: true };
            }
            id = id.wrapping_add(1);
        }
        let new_id = self.string_ids.size() as u32;
        self.string_ids.push_back_copy(index.p());
        StringEscapeAnalysisReducerDeduplicatorDuplicatedId { id: new_id, duplicated: false }
    }

    #[inline]
    pub unsafe fn clone(&self, zone: Ptr<Zone>) -> Ptr<Self> {
        zone.make_string_escape_analysis_reducer_deduplicator(self.string_ids.p())
    }

    #[inline]
    pub unsafe fn construct(&self, string_ids: Ptr<ZoneVector<ElidedStringPart>>) {
        self.string_ids.construct_copy(string_ids);
    }
}

pub unsafe fn is_string_concatenation(op: Ptr<Operation>) -> bool {
    op.is::<{ OperationT::<StringConcatOp>::OPCODE as u8 }>()
        || op.is::<{ OperationT::<NewConsStringOp>::OPCODE as u8 }>()
}

impl StringEscapeAnalyzer {
    pub unsafe fn run(&self) {
        let mut processed = self.graph.block_count();
        while processed > 0 {
            let block_index = BlockIndex::with_id(processed - 1);
            let block = self.graph.get_block_index(block_index);
            self.process_block(block);
            processed -= 1;
        }
        // Because of loop phis, some StringConcat could now be escaping even though
        // they weren't escaping on first use.
        self.reprocess_string_concats();
        // Now that we know for a fact which StringConcat will be elided, we can
        // compute which FrameStates will need to be reconstructed in the reducer.
        self.compute_frame_states_to_reconstruct();
    }

    pub unsafe fn mark_next_frame_state_input_as_escaping(&self, it: Ptr<FrameStateDataIterator>) {
        match it.current_instr() {
            FrameStateDataInstr::Input => {
                let mut type_ = MachineType::new();
                let mut input = OpIndex::new();
                it.consume_input(type_.p(), input.p());
                self.mark_as_escaping(input);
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

    pub unsafe fn process_frame_state(&self, index: V<AnyFrameState>, framestate: Ptr<FrameStateOp>) {
        self.m().max_frame_state_input_count = self.max_frame_state_input_count.max(framestate.input_count as u32);
        let range = framestate.inputs_frame_state_op();
        for at_1 in rt::each(range.begin(), range.end()) {
            let input_idx = V::<Any>::from_op_index(*at_1);
            if is_string_concatenation(self.graph.get(input_idx.base)) {
                // This FrameState has a StringConcat as input, so we might need to
                // recreate it in the reducer.
                self.maybe_to_reconstruct_frame_states.push_back_copy(index.p());
                break;
            }
        }
        // We need to mark the Function and the Receiver as escaping. See
        // https://crbug.com/40059369.
        let mut it = framestate.data.iterator(framestate.state_values());
        // Function
        self.mark_next_frame_state_input_as_escaping(it.p());
        // 1st parameter = receiver
        self.mark_next_frame_state_input_as_escaping(it.p());
        // Other FrameState uses are not considered as escaping.
    }

    pub unsafe fn process_block(&self, block: Ptr<Block>) {
        let range = reversed_iterator_range::<_, Ptr<iterator_range<OpIndexIterator>>>(Ptr::to(
            &mut self.graph.operation_indices(block),
        ));
        let begin = range.begin();
        let end = range.end();
        while ne_op_index_iterator(begin, end) {
            let index = V::<Any>::from_op_index(begin.deref());
            let op = self.graph.get(index.base);
            match op.opcode {
                Opcode::FrameState => {
                    self.process_frame_state(V::cast(index), (*op).cast::<FrameStateOp>());
                }
                Opcode::StringConcat | Opcode::NewConsString => {
                    // The inputs of a StringConcat are only escaping if the StringConcat
                    // itself is already escaping itself.
                    if self.is_escaping(index.base) {
                        self.mark_all_inputs_as_escaping(op);
                    } else {
                        self.maybe_non_escaping_string_concats.push_back(Ptr::to(&mut V::<String>::cast(index)));
                    }
                }
                Opcode::StringLength => {
                    // The first input to StringConcat is the length of the result, which
                    // means that StringLength won't prevent eliding StringConcat:
                    // StringLength(StringConcat(len, left, rigth)) == len
                }
                _ => {
                    // By default, all uses are considered as escaping their inputs.
                    self.mark_all_inputs_as_escaping(op);
                }
            }
            begin.inc();
        }
    }

    pub unsafe fn mark_all_inputs_as_escaping(&self, op: Ptr<Operation>) {
        let range = op.inputs();
        for at_1 in rt::each(range.begin(), range.end()) {
            let input = V::<Any>::from_op_index(*at_1);
            if !self.graph.get(input.base).is::<{ OperationT::<FrameStateOp>::OPCODE as u8 }>() {
                self.mark_as_escaping(input.base);
            }
        }
    }

    pub unsafe fn recursively_mark_all_string_concat_inputs_as_escaping(&self, concat: Ptr<Operation>) {
        rt::dcheck!(is_string_concatenation(concat));
        rt::object!(SmallVector<Ptr<Operation>, 16>, to_mark = <SmallVector<Ptr<Operation>, 16>>::construct());
        to_mark.push_back(concat);
        while !to_mark.empty() {
            let curr = *to_mark.back_mut();
            rt::dcheck!(is_string_concatenation(curr));
            to_mark.pop_back(1);
            let range = curr.inputs();
            for at_1 in rt::each(range.begin(), range.end()) {
                let input_index = V::<Any>::from_op_index(*at_1);
                let input = self.graph.get(input_index.base);
                if is_string_concatenation(input) && !self.is_escaping(input_index.base) {
                    self.mark_as_escaping(input_index.base);
                    to_mark.push_back(input);
                }
            }
        }
    }

    pub unsafe fn reprocess_string_concats(&self) {
        let max_op_input_count = u16::MAX as u32;
        if self.maybe_non_escaping_string_concats.size().wrapping_add(self.max_frame_state_input_count as usize)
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
                self.maybe_non_escaping_string_concats.begin_mut(),
                self.maybe_non_escaping_string_concats.end_mut(),
            ) {
                self.mark_as_escaping(index.base);
            }
            return;
        }
        for index in rt::values(
            self.maybe_non_escaping_string_concats.begin_mut(),
            self.maybe_non_escaping_string_concats.end_mut(),
        ) {
            if self.is_escaping(index.base) {
                self.recursively_mark_all_string_concat_inputs_as_escaping(self.graph.get(index.base));
            }
        }
    }

    pub unsafe fn compute_frame_states_to_reconstruct(&self) {
        for frame_state_idx in rt::values(
            self.maybe_to_reconstruct_frame_states.begin_mut(),
            self.maybe_to_reconstruct_frame_states.end_mut(),
        ) {
            let frame_state = (*self.graph.get(frame_state_idx.base)).cast::<FrameStateOp>();
            let range = frame_state.inputs_frame_state_op();
            for at_2 in rt::each(range.begin(), range.end()) {
                let input = V::<Any>::from_op_index(*at_2);
                if is_string_concatenation(self.graph.get(input.base)) && !self.is_escaping(input.base) {
                    self.recursive_mark_as_should_reconstruct(frame_state_idx);
                    break;
                }
            }
        }
    }
}
