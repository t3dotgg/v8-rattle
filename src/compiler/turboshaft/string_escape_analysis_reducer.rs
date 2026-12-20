// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/string-escape-analysis-reducer.cc, src/compiler/turboshaft/string-escape-analysis-reducer.h

use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::SmallVector_const_Operation_ptr_16;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::CreateArgumentsType;
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface_3260, Assembler_GraphVisitor_bef9};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor_cc5f;
use crate::src::compiler::turboshaft::deopt_data::{
    FrameStateData, FrameStateData_Builder, FrameStateData_Iterator_, frame_state_data_instr,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V_Any, V_AnyFrameState, V_String_, V_Word32};
use crate::src::compiler::turboshaft::js_generic_lowering_reducer::JSGenericLoweringReducer_eca8;
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, NewConsStringOp, Operation, OperationT_FrameStateOp, StringConcatOp, StringLengthOp, opcode,
};
use crate::src::compiler::turboshaft::sidetable::{FixedOpIndexSidetable_bool, SparseOpIndexSideTable_Deduplicator_ptr};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_3d8e;
use crate::src::copies::base::iterator::{Reversed_OpIndexIterator, iterator_range_reverse_iterator_OpIndexIterator};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    op_ne_OpIndexIterator_OpIndexIterator, reverse_iterator_OpIndexIterator,
};
use crate::src::copies::lib::__utility::pair::{pair_ElidedStringPart_2c67, pair_V_String__9a23};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_f846;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_4d9d;
use crate::src::flags::flags::v8_flags;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap_V_String__2740, ZoneVector_ElidedStringPart, ZoneVector_V_AnyFrameState, ZoneVector_V_String_,
};

pub unsafe fn IsStringConcatenation(op: *const Operation) -> bool {
    Operation::Is_StringConcatOp(op) || Operation::Is_NewConsStringOp(op)
}

impl StringEscapeAnalyzer {
    pub unsafe fn Run(this: *mut Self) {
        let mut processed = Graph::block_count((*this).graph_);
        while processed > 0 {
            let block_index = BlockIndex::new_u32(processed.wrapping_sub(1));
            let block: *const Block = Graph::Get_BlockIndex_const((*this).graph_, block_index);
            Self::ProcessBlock(this, block);
            processed = processed.wrapping_sub(1);
        }
        // Because of loop phis, some StringConcat could now be escaping even though
        // they weren't escaping on first use.
        Self::ReprocessStringConcats(this);
        // Now that we know for a fact which StringConcat will be elided, we can
        // compute which FrameStates will need to be reconstructed in the reducer.
        Self::ComputeFrameStatesToReconstruct(this);
    }

    pub unsafe fn MarkNextFrameStateInputAsEscaping(this: *mut Self, it: *mut FrameStateData_Iterator_) {
        match FrameStateData_Iterator_::current_instr(it) {
            frame_state_data_instr::kInput => {
                let mut type_ = MachineType::new();
                let mut input = OpIndex::new();
                FrameStateData_Iterator_::ConsumeInput(it, &raw mut type_, &raw mut input);
                Self::MarkAsEscaping(this, input);
            }
            frame_state_data_instr::kArgumentsElements
            | frame_state_data_instr::kArgumentsLength
            | frame_state_data_instr::kRestLength
            | frame_state_data_instr::kDematerializedObjectReference
            | frame_state_data_instr::kDematerializedObject
            | frame_state_data_instr::kDematerializedStringConcat
            | frame_state_data_instr::kDematerializedStringConcatReference
            | frame_state_data_instr::kUnusedRegister => {}
            _ => {}
        }
    }

    pub unsafe fn ProcessFrameState(this: *mut Self, index: V_AnyFrameState, framestate: *const FrameStateOp) {
        (*this).max_frame_state_input_count_ =
            (*this).max_frame_state_input_count_.max((*framestate).base.base.input_count as u32);
        let range_1 = OperationT_FrameStateOp::inputs_const(framestate as *const OperationT_FrameStateOp);
        for at_1 in rt::each(range_1.begin(), range_1.end()) {
            let input_idx = V_Any::new_OpIndex(*at_1);
            if IsStringConcatenation(Graph::Get_const((*this).graph_, input_idx.base)) {
                // This FrameState has a StringConcat as input, so we might need to
                // recreate it in the reducer.
                ZoneVector_V_AnyFrameState::push_back(
                    &raw mut (*this).maybe_to_reconstruct_frame_states_,
                    &raw const index,
                );
                break;
            }
        }
        // We need to mark the Function and the Receiver as escaping. See
        // https://crbug.com/40059369.
        let mut it = FrameStateData::iterator((*framestate).data, FrameStateOp::state_values(framestate));
        // Function
        Self::MarkNextFrameStateInputAsEscaping(this, &raw mut it);
        // 1st parameter = receiver
        Self::MarkNextFrameStateInputAsEscaping(this, &raw mut it);
    }

    pub unsafe fn ProcessBlock(this: *mut Self, block: *const Block) {
        let range_1 = Reversed_OpIndexIterator(&Graph::OperationIndices((*this).graph_, block));
        let mut begin_1 = iterator_range_reverse_iterator_OpIndexIterator::begin(&raw const range_1);
        let end_1 = iterator_range_reverse_iterator_OpIndexIterator::end(&raw const range_1);
        while op_ne_OpIndexIterator_OpIndexIterator(begin_1, end_1) {
            let index = V_Any::new_OpIndex(begin_1.op_deref());
            let op: *const Operation = Graph::Get_const((*this).graph_, index.base);
            match (*op).opcode {
                opcode::kFrameState => {
                    Self::ProcessFrameState(
                        this,
                        V_AnyFrameState::Cast_Any(index),
                        Operation::Cast_FrameStateOp_const(op),
                    );
                }
                opcode::kStringConcat | opcode::kNewConsString => {
                    // The inputs of a StringConcat are only escaping if the StringConcat
                    // itself is already escaping itself.
                    if Self::IsEscaping(this, index.base) {
                        Self::MarkAllInputsAsEscaping(this, op);
                    } else {
                        ZoneVector_V_String_::push_back(
                            &raw mut (*this).maybe_non_escaping_string_concats_,
                            &mut V_String_::Cast_Any(index),
                        );
                    }
                }
                opcode::kStringLength => {
                    // The first input to StringConcat is the length of the result, which
                    // means that StringLength won't prevent eliding StringConcat:
                    // StringLength(StringConcat(len, left, rigth)) == len
                }
                _ => {
                    // By default, all uses are considered as escaping their inputs.
                    Self::MarkAllInputsAsEscaping(this, op);
                }
            }
            reverse_iterator_OpIndexIterator::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn MarkAllInputsAsEscaping(this: *mut Self, op: *const Operation) {
        let range_1 = Operation::inputs(op);
        for at_1 in rt::each(range_1.begin(), range_1.end()) {
            let input = V_Any::new_OpIndex(*at_1);
            if !Operation::Is_FrameStateOp(Graph::Get_const((*this).graph_, input.base)) {
                Self::MarkAsEscaping(this, input.base);
            }
        }
    }

    pub unsafe fn RecursivelyMarkAllStringConcatInputsAsEscaping(this: *mut Self, concat: *const Operation) {
        rt::local!(to_mark, SmallVector_const_Operation_ptr_16);
        SmallVector_const_Operation_ptr_16::ctor(to_mark);
        let _to_mark = rt::guard(to_mark);
        SmallVector_const_Operation_ptr_16::push_back(to_mark, concat);
        while !SmallVector_const_Operation_ptr_16::empty(to_mark) {
            let curr = *SmallVector_const_Operation_ptr_16::back(to_mark);
            SmallVector_const_Operation_ptr_16::pop_back(to_mark, 1);
            let range_1 = Operation::inputs(curr);
            for at_1 in rt::each(range_1.begin(), range_1.end()) {
                let input_index = V_Any::new_OpIndex(*at_1);
                let input: *const Operation = Graph::Get_const((*this).graph_, input_index.base);
                if IsStringConcatenation(input) && !Self::IsEscaping(this, input_index.base) {
                    Self::MarkAsEscaping(this, input_index.base);
                    SmallVector_const_Operation_ptr_16::push_back(to_mark, input);
                }
            }
        }
    }

    pub unsafe fn ReprocessStringConcats(this: *mut Self) {
        let kMaxOpInputCount = u16::MAX as u32;
        if ZoneVector_V_String_::size(&raw const (*this).maybe_non_escaping_string_concats_)
            .wrapping_add((*this).max_frame_state_input_count_ as usize)
            > kMaxOpInputCount as usize
        {
            // There is a risk that in order to elide some StringConcat, we end up
            // needing more inputs for a FrameState than the maximum number of possible
            // inputs. Note that this is a bit of an overapproximation, but it should
            // still happen very rarely since it would require a huge function with
            // thousand of local variables and/or parameters. When this happens, we mark
            // all operations as "escaping", so that the reducer doesn't try to elide
            // anything.
            for index in rt::values(
                ZoneVector_V_String_::begin(&raw mut (*this).maybe_non_escaping_string_concats_),
                ZoneVector_V_String_::end(&raw mut (*this).maybe_non_escaping_string_concats_),
            ) {
                Self::MarkAsEscaping(this, index.base);
            }
            return;
        }
        for index in rt::values(
            ZoneVector_V_String_::begin(&raw mut (*this).maybe_non_escaping_string_concats_),
            ZoneVector_V_String_::end(&raw mut (*this).maybe_non_escaping_string_concats_),
        ) {
            if Self::IsEscaping(this, index.base) {
                Self::RecursivelyMarkAllStringConcatInputsAsEscaping(
                    this,
                    Graph::Get_const((*this).graph_, index.base),
                );
            }
        }
    }

    pub unsafe fn ComputeFrameStatesToReconstruct(this: *mut Self) {
        for frame_state_idx in rt::values(
            ZoneVector_V_AnyFrameState::begin(&raw mut (*this).maybe_to_reconstruct_frame_states_),
            ZoneVector_V_AnyFrameState::end(&raw mut (*this).maybe_to_reconstruct_frame_states_),
        ) {
            let frame_state: *const FrameStateOp =
                Operation::Cast_FrameStateOp_const(Graph::Get_const((*this).graph_, frame_state_idx.base));
            let range_2 = OperationT_FrameStateOp::inputs_const(frame_state as *const OperationT_FrameStateOp);
            for at_2 in rt::each(range_2.begin(), range_2.end()) {
                let input = V_Any::new_OpIndex(*at_2);
                if IsStringConcatenation(Graph::Get_const((*this).graph_, input.base))
                    && !Self::IsEscaping(this, input.base)
                {
                    Self::RecursiveMarkAsShouldReconstruct(this, frame_state_idx);
                    break;
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEscapeAnalyzer {
    pub graph_: *const Graph,
    pub zone_: *mut Zone,
    // {escaping_operations_and_frame_states_to_recreate_} is used for 2 things:
    //   - For FrameState OpIndex, if the stored value is `true`, then the reducer
    //     should later reconstruct this FrameState (because it either contains an
    //     elided StringConcat, or because it's the parent of such a FrameState).
    //   - For other OpIndex, if the value stored is `true`, then the value is
    //     definitely escaping, and should not be elided (and its inputs shouldn't
    //     be elided either, etc.).
    // This could easily be split in 2 variables, but it saves space to use a
    // single variable for this.
    pub escaping_operations_and_frame_states_to_reconstruct_: FixedOpIndexSidetable_bool,
    // When we visit a StringConcat for the first time and it's not already in
    // {escaping_operations_}, we can't know for sure yet that it will never be
    // escaping, because of loop phis. So, we store it in
    // {maybe_non_escaping_string_concats_}, which we revisit after having visited
    // the whole graph, and only after this revisit do we know for sure that
    // StringConcat that are not in {escaping_operations_} do not indeed escape.
    pub maybe_non_escaping_string_concats_: ZoneVector_V_String_,
    pub maybe_to_reconstruct_frame_states_: ZoneVector_V_AnyFrameState,
    pub max_frame_state_input_count_: u32,
}

impl StringEscapeAnalyzer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn new(graph: *const Graph, phase_zone: *mut Zone) -> Self {
        let mut this = Self {
            graph_: graph,
            zone_: phase_zone,
            escaping_operations_and_frame_states_to_reconstruct_: rt::room!(FixedOpIndexSidetable_bool),
            maybe_non_escaping_string_concats_: rt::room!(ZoneVector_V_String_),
            maybe_to_reconstruct_frame_states_: rt::room!(ZoneVector_V_AnyFrameState),
            max_frame_state_input_count_: 0,
        };
        this.escaping_operations_and_frame_states_to_reconstruct_ =
            FixedOpIndexSidetable_bool::new(Graph::op_id_count(graph) as usize, false, this.zone_, graph);
        this.maybe_non_escaping_string_concats_ = ZoneVector_V_String_::new(phase_zone);
        this.maybe_to_reconstruct_frame_states_ = ZoneVector_V_AnyFrameState::new(phase_zone);
        this.max_frame_state_input_count_ = 0;
        this
    }

    #[inline]
    pub unsafe fn IsEscaping(this: *const Self, idx: OpIndex) -> bool {
        *FixedOpIndexSidetable_bool::op_index_const(
            &raw const (*this).escaping_operations_and_frame_states_to_reconstruct_,
            idx,
        )
    }

    #[inline]
    pub unsafe fn ShouldReconstructFrameState(this: *mut Self, idx: V_AnyFrameState) -> bool {
        *FixedOpIndexSidetable_bool::op_index(
            &raw mut (*this).escaping_operations_and_frame_states_to_reconstruct_,
            idx.base,
        )
    }

    #[inline]
    pub unsafe fn MarkAsEscaping(this: *mut Self, index: OpIndex) {
        *FixedOpIndexSidetable_bool::op_index(
            &raw mut (*this).escaping_operations_and_frame_states_to_reconstruct_,
            index,
        ) = true;
    }

    #[inline]
    pub unsafe fn RecursiveMarkAsShouldReconstruct(this: *mut Self, idx: V_AnyFrameState) {
        *FixedOpIndexSidetable_bool::op_index(
            &raw mut (*this).escaping_operations_and_frame_states_to_reconstruct_,
            idx.base,
        ) = true;
        let mut frame_state = Operation::Cast_FrameStateOp_const(Graph::Get_const((*this).graph_, idx.base));
        while (*frame_state).inlined {
            let parent = FrameStateOp::parent_frame_state(frame_state);
            *FixedOpIndexSidetable_bool::op_index(
                &raw mut (*this).escaping_operations_and_frame_states_to_reconstruct_,
                parent.base,
            ) = true;
            frame_state = Operation::Cast_FrameStateOp_const(Graph::Get_const((*this).graph_, parent.base));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEscapeAnalysisReducer_6c3f {
    pub base: JSGenericLoweringReducer_eca8,
    pub analyzer_: StringEscapeAnalyzer,
    // Map from input OpIndex of elided strings to the pair of output OpIndex
    // that are their left and right sides of the concatenation.
    pub elided_strings_: ZoneAbslFlatHashMap_V_String__2740,
    // Mapping from input-graph FrameState to the corresponding deduplicator.
    pub deduplicators_: SparseOpIndexSideTable_Deduplicator_ptr,
}

impl StringEscapeAnalysisReducer_6c3f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSGenericLoweringReducer_eca8::ctor(this as *mut JSGenericLoweringReducer_eca8);
        (*this).analyzer_ = StringEscapeAnalyzer::new(
            Assembler_GraphVisitor_bef9::input_graph(Self::Asm(this)),
            Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)),
        );
        ZoneAbslFlatHashMap_V_String__2740::ctor(
            &raw mut (*this).elided_strings_,
            Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)),
            0,
        );
        SparseOpIndexSideTable_Deduplicator_ptr::ctor(
            &raw mut (*this).deduplicators_,
            Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)),
            Assembler_GraphVisitor_bef9::input_graph(Self::Asm(this)),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SparseOpIndexSideTable_Deduplicator_ptr::dtor(&raw mut (*this).deduplicators_);
        ZoneAbslFlatHashMap_V_String__2740::dtor(&raw mut (*this).elided_strings_);
        StringEscapeAnalyzer::dtor(&raw mut (*this).analyzer_);
        JSGenericLoweringReducer_eca8::dtor(this as *mut JSGenericLoweringReducer_eca8);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_bef9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_bef9
    }
}

// ElidedStringPart is an input of a StringConcat that is getting elided. It
// could be either a regular String that appears in the output graph
// (kNotElided), or another StringConcat that got elided as well (kElided).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEscapeAnalysisReducer_6c3f_ElidedStringPart {
    pub data: StringEscapeAnalysisReducer_6c3f_ElidedStringPart_Union,
    pub kind: StringEscapeAnalysisReducer_6c3f_ElidedStringPart_Kind,
}

pub type StringEscapeAnalysisReducer_6c3f_ElidedStringPart_Kind = u8;
pub mod string_escape_analysis_reducer_6c3f_elided_string_part_kind {
    pub const kNotElided: u8 = 0;
    pub const kElided: u8 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEscapeAnalysisReducer_6c3f_ElidedStringPart_Union {
    pub og_index: V_String_,
}

impl StringEscapeAnalysisReducer_6c3f_ElidedStringPart_Union {
    #[inline(always)]
    pub unsafe fn ig_index(&self) -> *mut V_String_ { &raw const *self as *mut V_String_ }
}

impl StringEscapeAnalysisReducer_6c3f_ElidedStringPart {
    #[inline]
    pub unsafe fn Elided(ig_index: V_String_) -> Self {
        Self::new(string_escape_analysis_reducer_6c3f_elided_string_part_kind::kElided, ig_index)
    }

    #[inline]
    pub unsafe fn NotElided(og_index: V_String_) -> Self {
        Self::new(string_escape_analysis_reducer_6c3f_elided_string_part_kind::kNotElided, og_index)
    }

    #[inline]
    pub unsafe fn is_elided(self) -> bool {
        self.kind == string_escape_analysis_reducer_6c3f_elided_string_part_kind::kElided
    }

    #[inline]
    pub unsafe fn og_index(self) -> V_String_ { self.data.og_index }

    #[inline]
    pub unsafe fn ig_index(mut self) -> V_String_ { *self.data.ig_index() }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        if self.kind != other.kind {
            return false;
        }
        match self.kind {
            string_escape_analysis_reducer_6c3f_elided_string_part_kind::kElided => {
                return self.ig_index().base.op_eq(other.ig_index().base);
            }
            string_escape_analysis_reducer_6c3f_elided_string_part_kind::kNotElided => {
                return self.og_index().base.op_eq(other.og_index().base);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn new(kind: StringEscapeAnalysisReducer_6c3f_ElidedStringPart_Kind, index: V_String_) -> Self {
        Self {
            data: {
                let mut v_1 = rt::room!(StringEscapeAnalysisReducer_6c3f_ElidedStringPart_Union);
                v_1.og_index = index;
                v_1
            },
            kind,
        }
    }
}

impl StringEscapeAnalysisReducer_6c3f {
    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        if (*v8_flags.p()).turboshaft_string_concat_escape_analysis.to_bool() {
            StringEscapeAnalyzer::Run(&raw mut (*this).analyzer_);
        }
    }

    #[inline]
    pub unsafe fn ReduceInputGraphStringConcat(
        this: *mut Self,
        ig_index: V_String_,
        op: *const StringConcatOp,
    ) -> V_String_ {
        'no_change: {
            if !(*v8_flags.p()).turboshaft_string_concat_escape_analysis.to_bool() {
                break 'no_change;
            }
            if StringEscapeAnalyzer::IsEscaping(&raw const (*this).analyzer_, ig_index.base) {
                break 'no_change;
            }
            // We're eliding this StringConcat.
            let left = Self::GetElidedStringInput(this, StringConcatOp::left(op));
            let right = Self::GetElidedStringInput(this, StringConcatOp::right(op));
            raw_hash_set_4d9d::insert(
                &raw mut (*this).elided_strings_.base.base.base,
                &mut pair_V_String__9a23::new_V_String__ref_2816(
                    ig_index,
                    pair_ElidedStringPart_2c67::new_f935(left, right),
                ),
            );
            return V_String_::Invalid();
        }
        V_String_::new_OpIndex(UniformReducerAdapter_3d8e::ReduceInputGraphStringConcat(
            this as *mut UniformReducerAdapter_3d8e,
            ig_index.base,
            op,
        ))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphNewConsString(
        this: *mut Self,
        ig_index: V_String_,
        op: *const NewConsStringOp,
    ) -> V_String_ {
        'no_change: {
            if !(*v8_flags.p()).turboshaft_string_concat_escape_analysis.to_bool() {
                break 'no_change;
            }
            if StringEscapeAnalyzer::IsEscaping(&raw const (*this).analyzer_, ig_index.base) {
                break 'no_change;
            }
            // We're eliding this NewConsString.
            let left = Self::GetElidedStringInput(this, NewConsStringOp::first(op));
            let right = Self::GetElidedStringInput(this, NewConsStringOp::second(op));
            raw_hash_set_4d9d::insert(
                &raw mut (*this).elided_strings_.base.base.base,
                &mut pair_V_String__9a23::new_V_String__ref_2816(
                    ig_index,
                    pair_ElidedStringPart_2c67::new_f935(left, right),
                ),
            );
            return V_String_::Invalid();
        }
        V_String_::new_OpIndex(UniformReducerAdapter_3d8e::ReduceInputGraphNewConsString(
            this as *mut UniformReducerAdapter_3d8e,
            ig_index.base,
            op,
        ))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphFrameState(
        this: *mut Self,
        ig_index: V_AnyFrameState,
        frame_state: *const FrameStateOp,
    ) -> V_AnyFrameState {
        'no_change: {
            if !(*v8_flags.p()).turboshaft_string_concat_escape_analysis.to_bool() {
                break 'no_change;
            }
            if !StringEscapeAnalyzer::ShouldReconstructFrameState(&raw mut (*this).analyzer_, ig_index) {
                break 'no_change;
            }
            return Self::BuildFrameState(this, frame_state, ig_index.base);
        }
        V_AnyFrameState::new_OpIndex(UniformReducerAdapter_3d8e::ReduceInputGraphFrameState(
            this as *mut UniformReducerAdapter_3d8e,
            ig_index.base,
            frame_state,
        ))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphStringLength(
        this: *mut Self,
        ig_index: V_Word32,
        op: *const StringLengthOp,
    ) -> V_Word32 {
        'no_change: {
            if !(*v8_flags.p()).turboshaft_string_concat_escape_analysis.to_bool() {
                break 'no_change;
            }
            let input_index = StringLengthOp::string(op);
            let string_concat_input = Operation::TryCast_StringConcatOp(Graph::Get_const(
                Assembler_GraphVisitor_bef9::input_graph(Self::Asm(this)),
                input_index.base,
            ));
            if !string_concat_input.is_null()
                && !StringEscapeAnalyzer::IsEscaping(&raw const (*this).analyzer_, input_index.base)
            {
                return AssemblerOpInterface_3260::UntagSmi(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    GraphVisitor_cc5f::MapToNewGraph_0_Smi(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f,
                        StringConcatOp::length(string_concat_input),
                        -1,
                    ),
                );
            } else {
                let new_cons_string_input = Operation::TryCast_NewConsStringOp(Graph::Get_const(
                    Assembler_GraphVisitor_bef9::input_graph(Self::Asm(this)),
                    input_index.base,
                ));
                if !new_cons_string_input.is_null()
                    && !StringEscapeAnalyzer::IsEscaping(&raw const (*this).analyzer_, input_index.base)
                {
                    return GraphVisitor_cc5f::MapToNewGraph_0_Word32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f,
                        NewConsStringOp::length(new_cons_string_input),
                        -1,
                    );
                }
            }
        }
        V_Word32::new_OpIndex(UniformReducerAdapter_3d8e::ReduceInputGraphStringLength(
            this as *mut UniformReducerAdapter_3d8e,
            ig_index.base,
            op,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEscapeAnalysisReducer_6c3f_Deduplicator {
    // TODO(dmercadier): consider using a linked list for {string_ids_} so that
    // we don't ever need to clone it.
    pub string_ids_: ZoneVector_ElidedStringPart,
}

impl StringEscapeAnalysisReducer_6c3f_Deduplicator {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { string_ids_: ZoneVector_ElidedStringPart::new(zone) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEscapeAnalysisReducer_6c3f_Deduplicator_DuplicatedId {
    pub id: u32,
    pub duplicated: bool,
}

impl StringEscapeAnalysisReducer_6c3f_Deduplicator {
    #[inline]
    pub unsafe fn GetDuplicatedIdForElidedString(
        this: *mut Self,
        index: StringEscapeAnalysisReducer_6c3f_ElidedStringPart,
    ) -> StringEscapeAnalysisReducer_6c3f_Deduplicator_DuplicatedId {
        // TODO(dmercadier): do better than a linear search here.
        let mut id: u32 = 0;
        while (id as usize) < ZoneVector_ElidedStringPart::size(&raw const (*this).string_ids_) {
            if (*ZoneVector_ElidedStringPart::op_index(&raw mut (*this).string_ids_, id as usize)).op_eq(index) {
                return StringEscapeAnalysisReducer_6c3f_Deduplicator_DuplicatedId { id, duplicated: true };
            }
            id = id.wrapping_add(1);
        }
        let new_id = ZoneVector_ElidedStringPart::size(&raw const (*this).string_ids_) as u32;
        ZoneVector_ElidedStringPart::push_back(&raw mut (*this).string_ids_, &raw const index);
        StringEscapeAnalysisReducer_6c3f_Deduplicator_DuplicatedId { id: new_id, duplicated: false }
    }

    #[inline]
    pub unsafe fn clone(this: *const Self, zone: *mut Zone) -> *mut Self {
        Zone::New_Deduplicator_7545(zone, &raw const (*this).string_ids_)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, string_ids: *const ZoneVector_ElidedStringPart) {
        ZoneVector_ElidedStringPart::ctor(&raw mut (*this).string_ids_, string_ids);
    }
}

impl StringEscapeAnalysisReducer_6c3f {
    #[inline]
    pub unsafe fn BuildFrameState(
        this: *mut Self,
        input_frame_state: *const FrameStateOp,
        ig_index: OpIndex,
    ) -> V_AnyFrameState {
        let info: *const FrameStateInfo = (*(*input_frame_state).data).frame_state_info;
        rt::local!(builder, FrameStateData_Builder);
        FrameStateData_Builder::ctor(builder);
        let _builder = rt::guard(builder);
        let mut it = FrameStateData::iterator((*input_frame_state).data, FrameStateOp::state_values(input_frame_state));
        let mut deduplicator = std::ptr::null_mut::<StringEscapeAnalysisReducer_6c3f_Deduplicator>();
        if (*input_frame_state).inlined {
            let parent_ig_index = FrameStateOp::parent_frame_state(input_frame_state);
            FrameStateData_Builder::AddParentFrameState(
                builder,
                GraphVisitor_cc5f::MapToNewGraph_0_AnyFrameState(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f,
                    parent_ig_index,
                    -1,
                ),
            );
            deduplicator = StringEscapeAnalysisReducer_6c3f_Deduplicator::clone(
                *SparseOpIndexSideTable_Deduplicator_ptr::op_index(
                    &raw mut (*this).deduplicators_,
                    parent_ig_index.base,
                ),
                Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)),
            );
        } else {
            deduplicator = Zone::New_Deduplicator_Zone_ptr(
                Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)),
                &mut Assembler_GraphVisitor_bef9::phase_zone(Self::Asm(this)),
            );
        }
        *SparseOpIndexSideTable_Deduplicator_ptr::op_index(&raw mut (*this).deduplicators_, ig_index) = deduplicator;
        // Closure
        Self::BuildFrameStateInput(this, builder, &raw mut it, deduplicator);
        // Parameters
        let mut i: i32 = 0;
        while i < FrameStateInfo::parameter_count(info) as i32 {
            Self::BuildFrameStateInput(this, builder, &raw mut it, deduplicator);
            i = i.wrapping_add(1);
        }
        // Context
        Self::BuildFrameStateInput(this, builder, &raw mut it, deduplicator);
        // Registers/locals
        let mut i: i32 = 0;
        while i < FrameStateInfo::local_count(info) {
            Self::BuildFrameStateInput(this, builder, &raw mut it, deduplicator);
            i = i.wrapping_add(1);
        }
        // Accumulator
        let mut i: i32 = 0;
        while i < FrameStateInfo::stack_count(info) {
            Self::BuildFrameStateInput(this, builder, &raw mut it, deduplicator);
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface_3260::FrameState_AnyFrameState(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            FrameStateData_Builder::Inputs(builder),
            FrameStateData_Builder::inlined(builder),
            FrameStateData_Builder::AllocateFrameStateData(
                builder,
                info,
                Assembler_GraphVisitor_bef9::graph_zone(Self::Asm(this)),
            ),
        )
    }

    #[inline]
    pub unsafe fn BuildFrameStateInput(
        this: *mut Self,
        builder: *mut FrameStateData_Builder,
        it: *mut FrameStateData_Iterator_,
        deduplicator: *mut StringEscapeAnalysisReducer_6c3f_Deduplicator,
    ) {
        match FrameStateData_Iterator_::current_instr(it) {
            frame_state_data_instr::kInput => {
                let mut type_ = MachineType::new();
                let mut input = OpIndex::new();
                FrameStateData_Iterator_::ConsumeInput(it, &raw mut type_, &raw mut input);
                if raw_hash_set_4d9d::contains_V_String_(
                    &raw const (*this).elided_strings_.base.base.base,
                    &V_String_::new_OpIndex(input),
                ) {
                    Self::BuildMaybeElidedString(
                        this,
                        builder,
                        StringEscapeAnalysisReducer_6c3f_ElidedStringPart::Elided(V_String_::new_OpIndex(input)),
                        deduplicator,
                    );
                } else {
                    FrameStateData_Builder::AddInput(
                        builder,
                        type_,
                        GraphVisitor_cc5f::MapToNewGraph_0(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f,
                            input,
                            -1,
                        ),
                    );
                }
            }
            frame_state_data_instr::kDematerializedObject => {
                let mut old_id: u32 = 0;
                let mut field_count: u32 = 0;
                FrameStateData_Iterator_::ConsumeDematerializedObject(it, &raw mut old_id, &raw mut field_count);
                FrameStateData_Builder::AddDematerializedObject(builder, old_id, field_count);
                let mut i: u32 = 0;
                while i < field_count {
                    Self::BuildFrameStateInput(this, builder, it, deduplicator);
                    i = i.wrapping_add(1);
                }
            }
            frame_state_data_instr::kDematerializedObjectReference => {
                let mut old_id: u32 = 0;
                FrameStateData_Iterator_::ConsumeDematerializedObjectReference(it, &raw mut old_id);
                FrameStateData_Builder::AddDematerializedObjectReference(builder, old_id);
            }
            frame_state_data_instr::kArgumentsElements => {
                let mut type_: CreateArgumentsType = 0;
                FrameStateData_Iterator_::ConsumeArgumentsElements(it, &raw mut type_);
                FrameStateData_Builder::AddArgumentsElements(builder, type_);
            }
            frame_state_data_instr::kArgumentsLength => {
                FrameStateData_Iterator_::ConsumeArgumentsLength(it);
                FrameStateData_Builder::AddArgumentsLength(builder);
            }
            frame_state_data_instr::kRestLength => {
                FrameStateData_Iterator_::ConsumeRestLength(it);
                FrameStateData_Builder::AddRestLength(builder);
            }
            frame_state_data_instr::kUnusedRegister => {
                FrameStateData_Iterator_::ConsumeUnusedRegister(it);
                FrameStateData_Builder::AddUnusedRegister(builder);
            }
            frame_state_data_instr::kDematerializedStringConcat
            | frame_state_data_instr::kDematerializedStringConcatReference => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn BuildMaybeElidedString(
        this: *mut Self,
        builder: *mut FrameStateData_Builder,
        maybe_elided: StringEscapeAnalysisReducer_6c3f_ElidedStringPart,
        deduplicator: *mut StringEscapeAnalysisReducer_6c3f_Deduplicator,
    ) {
        if maybe_elided.is_elided() {
            let dup_id = StringEscapeAnalysisReducer_6c3f_Deduplicator::GetDuplicatedIdForElidedString(
                deduplicator,
                maybe_elided,
            );
            if dup_id.duplicated {
                // For performance reasons, we de-duplicate repeated StringConcat inputs
                // in the FrameState. Unlike for elided objects, deduplication has no
                // impact on correctness.
                FrameStateData_Builder::AddDematerializedStringConcatReference(builder, dup_id.id);
                return;
            }
            FrameStateData_Builder::AddDematerializedStringConcat(builder, dup_id.id);
            let inputs = *raw_hash_map_f846::at_V_String__e272(
                &raw mut (*this).elided_strings_.base.base,
                &maybe_elided.ig_index(),
            );
            Self::BuildMaybeElidedString(this, builder, inputs.first, deduplicator);
            Self::BuildMaybeElidedString(this, builder, inputs.second, deduplicator);
        } else {
            FrameStateData_Builder::AddInput(builder, MachineType::AnyTagged(), maybe_elided.og_index().base);
        }
    }

    #[inline]
    pub unsafe fn GetElidedStringInput(
        this: *mut Self,
        ig_index: V_String_,
    ) -> StringEscapeAnalysisReducer_6c3f_ElidedStringPart {
        if raw_hash_set_4d9d::contains_V_String_(&raw const (*this).elided_strings_.base.base.base, &raw const ig_index)
        {
            StringEscapeAnalysisReducer_6c3f_ElidedStringPart::Elided(ig_index)
        } else {
            StringEscapeAnalysisReducer_6c3f_ElidedStringPart::NotElided(GraphVisitor_cc5f::MapToNewGraph_0_String_(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f,
                ig_index,
                -1,
            ))
        }
    }
}
