// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/decompression-optimization.cc

use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_ec6eb, reverse_iterator};
use crate::lib::span::__Cr_span_af3c9;
use crate::src::base::iterator::{base_Reversed_T_112_9e7f9, iterator_range_91e4};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OperationIterator};
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, Float, OpIndex, UntaggedUnion, Word};
use crate::src::compiler::turboshaft::operations::{
    CallOp, ChangeOp, ComparisonOp, ConstantOp, DidntThrowOp, LoadOp, Operation, OperationT, ParameterOp, PhiOp,
    ProjectionOp, ShiftOp, StoreOp, TaggedBitcastOp, WordBinopOp, constant_op_kind, opcode, tagged_bitcast_op_kind,
};
use crate::src::compiler::turboshaft::representations::{
    MaybeRegisterRepresentation, RegisterRepresentation, WordRepresentation, maybe_register_representation_enum,
    op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::FixedOpIndexSidetable;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

/// Analyze the uses of values to determine if a compressed value has any uses
/// that need it to be decompressed. Since this analysis looks at uses, we
/// iterate the graph backwards, updating the analysis state for the inputs of an
/// operation. Due to loop phis, we need to compute a fixed-point. Therefore, we
/// re-visit the loop if a loop phi backedge changes something. As a performance
/// optimization, we keep track of operations (`candidates`) that need to be
/// updated potentially, so that we don't have to walk the whole graph again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecompressionAnalyzer {
    pub graph: *const Graph,
    pub phase_zone: *mut Zone,
    pub is_wasm: bool,
    /// We use `uint8_t` instead of `bool` here to avoid the bitvector optimization
    /// of std::vector.
    pub needs_decompression: FixedOpIndexSidetable<u8>,
    pub candidates: ZoneVector<OpIndex>,
}

impl rt::Destroy for DecompressionAnalyzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecompressionAnalyzer) { DecompressionAnalyzer::dtor(this) }
}

impl DecompressionAnalyzer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *const Graph, phase_zone: *mut Zone, is_wasm: bool) {
        (*this).graph = graph;
        (*this).phase_zone = phase_zone;
        (*this).is_wasm = is_wasm;
        (*this).needs_decompression = FixedOpIndexSidetable::<u8>::turboshaft_new_usize_Zone_ptr_Graph_ptr_53349(
            Graph::op_id_count(graph) as usize,
            phase_zone,
            graph,
        );
        (*this).candidates = ZoneVector::<OpIndex>::new(phase_zone);
        ZoneVector::<OpIndex>::internal_reserve_usize_5e1d3(
            &raw mut (*this).candidates,
            (Graph::op_id_count(graph) / 8) as usize,
        );
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut next_block_id = Graph::block_count((*this).graph).wrapping_sub(1) as i32;
        while next_block_id >= 0 {
            let block_index = BlockIndex::new_u32(next_block_id as u32);
            next_block_id = next_block_id.wrapping_sub(1);
            let block = Graph::Get_BlockIndex_const((*this).graph, block_index);
            if Block::IsLoop(block) {
                Self::ProcessBlock_1(this, block, &raw mut next_block_id);
            } else {
                Self::ProcessBlock_0(this, block, &raw mut next_block_id);
            }
        }
    }

    #[inline]
    pub unsafe fn NeedsDecompression(this: *mut Self, op: OpIndex) -> bool {
        *FixedOpIndexSidetable::<u8>::op_index(&raw mut (*this).needs_decompression, op) != 0
    }

    #[inline]
    pub unsafe fn NeedsDecompression_Operation_ref(this: *mut Self, op: *const Operation) -> bool {
        Self::NeedsDecompression(this, Graph::Index((*this).graph, op))
    }

    #[inline]
    pub unsafe fn MarkAsNeedsDecompression(this: *mut Self, op: OpIndex) -> bool {
        let p_1 = FixedOpIndexSidetable::<u8>::op_index(&raw mut (*this).needs_decompression, op);
        *p_1 = true as u8;
        *p_1 != 0
    }

    #[inline]
    pub unsafe fn ProcessBlock_0(this: *mut Self, block: *const Block, next_block_id: *mut i32) {
        let range_1 = base_Reversed_T_112_9e7f9::<Graph_OperationIterator<*const Graph>>(&Graph::operations_const(
            (*this).graph,
            block,
        ));
        let mut begin_1 = iterator_range_91e4::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range_91e4::base_end_const_5cd47(&raw const range_1);
        while __Cr_op_ne_T_T_222_ec6eb::<*const Graph>(begin_1, end_1) {
            let op = begin_1.__Cr_op_deref_const_f9a7f();
            Self::ProcessOperation(this, op);
            reverse_iterator::<Graph_OperationIterator<*const Graph>>::__Cr_op_inc_d49d6(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ProcessBlock_1(this: *mut Self, block: *const Block, next_block_id: *mut i32) {
        let range_1 = base_Reversed_T_112_9e7f9::<Graph_OperationIterator<*const Graph>>(&Graph::operations_const(
            (*this).graph,
            block,
        ));
        let mut begin_1 = iterator_range_91e4::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range_91e4::base_end_const_5cd47(&raw const range_1);
        while __Cr_op_ne_T_T_222_ec6eb::<*const Graph>(begin_1, end_1) {
            let op = begin_1.__Cr_op_deref_const_f9a7f();
            if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(op)
                && Self::NeedsDecompression_Operation_ref(this, op)
            {
                let phi = Operation::Cast_const::<PhiOp>(op);
                if !Self::NeedsDecompression(this, PhiOp::back_edge(phi).base) {
                    let backedge = Block::LastPredecessor(block);
                    *next_block_id = (*next_block_id).max(Block::index(backedge).id() as i32);
                }
            }
            Self::ProcessOperation(this, op);
            reverse_iterator::<Graph_OperationIterator<*const Graph>>::__Cr_op_inc_d49d6(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn TryGetWasmCall(this: *const Self, maybe_didnt_throw: OpIndex) -> *const CallOp {
        let didnt_throw = Operation::turboshaft_TryCast_const_1024_c504d::<
            DidntThrowOp,
            { OperationT::<DidntThrowOp>::turboshaft_opcode_2ed47 },
        >(Graph::Get_const((*this).graph, maybe_didnt_throw));
        if !didnt_throw.is_null() {
            let call = Operation::turboshaft_TryCast_const_1024_c504d::<
                CallOp,
                { OperationT::<CallOp>::turboshaft_opcode_d52f4 },
            >(Graph::Get_const((*this).graph, DidntThrowOp::throwing_operation(didnt_throw)));
            if !call.is_null() {
                if CallDescriptor::IsAnyWasmFunctionCall((*(*call).descriptor).descriptor) {
                    return call;
                }
            }
        }
        std::ptr::null::<CallOp>()
    }

    pub unsafe fn ProcessOperation(this: *mut Self, op: *const Operation) {
        match (*op).opcode {
            opcode::kStore => {
                let store = Operation::Cast_const::<StoreOp>(op);
                Self::MarkAsNeedsDecompression(this, StoreOp::base(store));
                if StoreOp::index(store).base.valid() {
                    Self::MarkAsNeedsDecompression(this, StoreOp::index(store).value());
                }
                if !(*store).stored_rep.IsCompressibleTagged() {
                    Self::MarkAsNeedsDecompression(this, StoreOp::value(store));
                }
            }
            opcode::kFrameState => {
                // The deopt code knows how to handle compressed inputs.
            }
            opcode::kMakeTuple => {
                // MakeTupleOp is not a real user, so it shouldn't mark its inputs as
                // needing decompression.
            }
            opcode::kPhi => {
                // Replicate the phi's state for its inputs.
                let phi = Operation::Cast_const::<PhiOp>(op);
                if Self::NeedsDecompression_Operation_ref(this, op) {
                    let range_1 = OperationT::<PhiOp>::turboshaft_inputs_const_1f6ad(phi as *const OperationT<PhiOp>);
                    for input in rt::values(range_1.begin(), range_1.end()) {
                        Self::MarkAsNeedsDecompression(this, input);
                    }
                } else {
                    ZoneVector::<OpIndex>::internal_push_back_T_ed28d(
                        &raw mut (*this).candidates,
                        &mut Graph::Index((*this).graph, op),
                    );
                }
            }
            opcode::kComparison => {
                let comp = Operation::Cast_const::<ComparisonOp>(op);
                if op_eq_MaybeRegisterRepresentation((*comp).rep.base, WordRepresentation::Word64().base.base) {
                    Self::MarkAsNeedsDecompression(this, ComparisonOp::left::<Any>(comp).base);
                    Self::MarkAsNeedsDecompression(this, ComparisonOp::right::<Any>(comp).base);
                }
            }
            opcode::kWordBinop => {
                let binary_op = Operation::Cast_const::<WordBinopOp>(op);
                if op_eq_MaybeRegisterRepresentation((*binary_op).rep.base.base, WordRepresentation::Word64().base.base)
                {
                    Self::MarkAsNeedsDecompression(this, WordBinopOp::left_Word(binary_op).base);
                    Self::MarkAsNeedsDecompression(this, WordBinopOp::right_Word(binary_op).base);
                }
            }
            opcode::kShift => {
                let shift_op = Operation::Cast_const::<ShiftOp>(op);
                if op_eq_MaybeRegisterRepresentation((*shift_op).rep.base.base, WordRepresentation::Word64().base.base)
                {
                    Self::MarkAsNeedsDecompression(this, ShiftOp::left::<Word>(shift_op).base);
                }
            }
            opcode::kChange => {
                let change = Operation::Cast_const::<ChangeOp>(op);
                if op_eq_MaybeRegisterRepresentation((*change).to.base, WordRepresentation::Word64().base.base)
                    && Self::NeedsDecompression_Operation_ref(this, op)
                {
                    Self::MarkAsNeedsDecompression(this, ChangeOp::input::<UntaggedUnion<Word, Float>>(change).base);
                }
            }
            opcode::kTaggedBitcast => {
                let bitcast = Operation::Cast_const::<TaggedBitcastOp>(op);
                if (*bitcast).kind != tagged_bitcast_op_kind::kSmi && Self::NeedsDecompression_Operation_ref(this, op) {
                    Self::MarkAsNeedsDecompression(this, TaggedBitcastOp::input(bitcast));
                } else {
                    ZoneVector::<OpIndex>::internal_push_back_T_ed28d(
                        &raw mut (*this).candidates,
                        &mut Graph::Index((*this).graph, op),
                    );
                }
            }
            opcode::kConstant => {
                if !Self::NeedsDecompression_Operation_ref(this, op) {
                    ZoneVector::<OpIndex>::internal_push_back_T_ed28d(
                        &raw mut (*this).candidates,
                        &mut Graph::Index((*this).graph, op),
                    );
                }
            }
            opcode::kLoad => {
                if !Self::NeedsDecompression_Operation_ref(this, op) {
                    ZoneVector::<OpIndex>::internal_push_back_T_ed28d(
                        &raw mut (*this).candidates,
                        &mut Graph::Index((*this).graph, op),
                    );
                }
                let load = Operation::Cast_const::<LoadOp>(op);
                if !LoadOp::index(load).base.valid()
                    && (*Graph::Get_const((*this).graph, LoadOp::base(load))).saturated_use_count.Is(1)
                {
                    // On x64, if the Index is invalid, we can rely on complex addressing
                    // mode to decompress the base, and can thus keep it compressed.
                    // We only do this if the use-count of the base is 1, in order to avoid
                    // having to decompress multiple time the same value.
                    Self::MarkAddressingBase(this, LoadOp::base(load));
                } else {
                    Self::MarkAsNeedsDecompression(this, LoadOp::base(load));
                    if LoadOp::index(load).base.valid() {
                        Self::MarkAsNeedsDecompression(this, LoadOp::index(load).value());
                    }
                }
            }
            opcode::kParameter => 'switch: {
                if !(*this).is_wasm {
                    break 'switch;
                }
                let param = Operation::Cast_const::<ParameterOp>(op);
                // Parameter 0 is the Wasm instance data in trusted space, which uses a
                // different cage base and must not be decompressed.
                if op_eq_MaybeRegisterRepresentation((*param).rep.base, RegisterRepresentation::Tagged().base)
                    && (*param).parameter_index > 0
                    && !Self::NeedsDecompression_Operation_ref(this, op)
                {
                    ZoneVector::<OpIndex>::internal_push_back_T_ed28d(
                        &raw mut (*this).candidates,
                        &mut Graph::Index((*this).graph, op),
                    );
                }
            }
            opcode::kDidntThrow => 'switch: {
                if !Self::TryGetWasmCall(this, Graph::Index((*this).graph, op)).is_null() {
                    if Operation::outputs_rep(op).size() == 1
                        && op_eq_MaybeRegisterRepresentation(
                            (*Operation::outputs_rep(op).op_index(0)).base,
                            RegisterRepresentation::Tagged().base,
                        )
                        && !Self::NeedsDecompression_Operation_ref(this, op)
                    {
                        ZoneVector::<OpIndex>::internal_push_back_T_ed28d(
                            &raw mut (*this).candidates,
                            &mut Graph::Index((*this).graph, op),
                        );
                    }
                    break 'switch;
                }
                let range_2 = Operation::inputs(op);
                for input in rt::values(range_2.begin(), range_2.end()) {
                    Self::MarkAsNeedsDecompression(this, input);
                }
            }
            opcode::kProjection => 'switch: {
                let proj = Operation::Cast_const::<ProjectionOp>(op);
                if !Self::TryGetWasmCall(this, ProjectionOp::input(proj).base).is_null() {
                    if op_eq_MaybeRegisterRepresentation((*proj).rep.base, RegisterRepresentation::Tagged().base)
                        && !Self::NeedsDecompression_Operation_ref(this, op)
                    {
                        ZoneVector::<OpIndex>::internal_push_back_T_ed28d(
                            &raw mut (*this).candidates,
                            &mut Graph::Index((*this).graph, op),
                        );
                    }
                    break 'switch;
                }
                let range_3 = Operation::inputs(op);
                for input in rt::values(range_3.begin(), range_3.end()) {
                    Self::MarkAsNeedsDecompression(this, input);
                }
            }
            _ => {
                let range_4 = Operation::inputs(op);
                for input in rt::values(range_4.begin(), range_4.end()) {
                    Self::MarkAsNeedsDecompression(this, input);
                }
            }
        }
    }

    /// Checks if {base_idx} (which should be the base of a LoadOp) can be kept
    /// compressed and decompressed using complex addressing mode. If not, marks it
    /// as needing decompressiong.
    pub unsafe fn MarkAddressingBase(this: *mut Self, base_idx: OpIndex) {
        let base = Graph::Get_const((*this).graph, base_idx);
        let load = Operation::turboshaft_TryCast_const_1024_c504d::<
            LoadOp,
            { OperationT::<LoadOp>::turboshaft_opcode_52898 },
        >(base);
        if !load.is_null() && (*load).loaded_rep.IsCompressibleTagged() {
            // We can keep {load} (the base) as compressed and untag with complex
            // addressing mode.
            return;
        }
        if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(base) {
            let mut keep_compressed = true;
            let range_1 = Operation::inputs(base);
            for input_idx in rt::values(range_1.begin(), range_1.end()) {
                let input = Graph::Get_const((*this).graph, input_idx);
                if !Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<LoadOp>::turboshaft_opcode_52898 }>(
                    input,
                ) || !Operation::IsOnlyUserOf(base, input, (*this).graph)
                    || !(*Operation::Cast_const::<LoadOp>(input)).loaded_rep.IsCompressibleTagged()
                {
                    keep_compressed = false;
                    break;
                }
            }
            if keep_compressed {
                return;
            }
        }
        Self::MarkAsNeedsDecompression(this, base_idx);
    }
}

/// The purpose of decompression optimization is to avoid unnecessary pointer
/// decompression operations. If a compressed value loaded from the heap is only
/// used as a Smi or to store it back into the heap, then there is no need to add
/// the root pointer to make it dereferencable. By performing this optimization
/// late in the pipeline, all the preceding phases can safely assume that
/// everything is decompressed and do not need to worry about the distinction
/// between compressed and uncompressed pointers.
/// Instead of using `CopyingPhase`, we directly mutate the operations after
/// the analysis. Doing it in-place is possible because we only modify operation
/// options.
pub unsafe fn RunDecompressionOptimization(graph: *mut Graph, phase_zone: *mut Zone, is_wasm: bool) {
    rt::local!(analyzer, DecompressionAnalyzer);
    DecompressionAnalyzer::ctor(analyzer, graph, phase_zone, is_wasm);
    let _analyzer = rt::guard(analyzer);
    DecompressionAnalyzer::Run(analyzer);
    for op_idx in rt::values(
        ZoneVector::<OpIndex>::begin(&raw mut (*analyzer).candidates),
        ZoneVector::<OpIndex>::end(&raw mut (*analyzer).candidates),
    ) {
        let op = Graph::Get(graph, op_idx);
        if DecompressionAnalyzer::NeedsDecompression_Operation_ref(analyzer, op) {
            continue;
        }
        match (*op).opcode {
            opcode::kConstant => {
                let constant = Operation::Cast::<ConstantOp>(op);
                if (*constant).kind == constant_op_kind::kHeapObject {
                    (*constant).kind = constant_op_kind::kCompressedHeapObject;
                }
            }
            opcode::kPhi => {
                let phi = Operation::Cast::<PhiOp>(op);
                if op_eq_MaybeRegisterRepresentation((*phi).rep.base, RegisterRepresentation::Tagged().base) {
                    (*phi).rep = RegisterRepresentation::Compressed();
                }
            }
            opcode::kLoad => {
                let load = Operation::Cast::<LoadOp>(op);
                if (*load).loaded_rep.IsCompressibleTagged() {
                    (*load).result_rep = RegisterRepresentation::Compressed();
                }
            }
            opcode::kTaggedBitcast => {
                let bitcast = Operation::Cast::<TaggedBitcastOp>(op);
                if op_eq_MaybeRegisterRepresentation((*bitcast).from.base, RegisterRepresentation::Tagged().base)
                    && (op_eq_MaybeRegisterRepresentation((*bitcast).to.base, RegisterRepresentation::WordPtr().base)
                        || (*bitcast).kind == tagged_bitcast_op_kind::kSmi)
                {
                    (*bitcast).from = RegisterRepresentation::Compressed();
                    (*bitcast).to = RegisterRepresentation::Word32();
                }
            }
            opcode::kParameter => {
                let param = Operation::Cast::<ParameterOp>(op);
                (*param).rep = RegisterRepresentation::Compressed();
            }
            opcode::kDidntThrow => {
                let didnt_throw = Operation::Cast::<DidntThrowOp>(op);
                (*didnt_throw).results_rep = RunDecompressionOptimization_kCompressedReps.p();
            }
            opcode::kProjection => {
                let proj = Operation::Cast::<ProjectionOp>(op);
                (*proj).rep = RegisterRepresentation::Compressed();
            }
            _ => {}
        }
    }
}

pub const RunDecompressionOptimization_kCompressedRep: RegisterRepresentation = RegisterRepresentation {
    base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kCompressed },
};

pub static RunDecompressionOptimization_kCompressedRep_: rt::Const<RegisterRepresentation> =
    rt::Const::new(RunDecompressionOptimization_kCompressedRep);

pub static RunDecompressionOptimization_kCompressedReps: rt::Const<base_Vector_d161b<RegisterRepresentation>> =
    rt::Const::new(base_Vector_d161b::<RegisterRepresentation> {
        span_: __Cr_span_af3c9::<RegisterRepresentation, *const RegisterRepresentation> {
            __data_: RunDecompressionOptimization_kCompressedRep_.p(),
            __size_: 1,
            _of: std::marker::PhantomData,
        },
    });
