// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/decompression-optimization.cc

use crate::lib::iterator::{ne_operation, reverse_iterator};
use crate::lib::span::span;
use crate::src::base::iterator::{IteratorRangeOperationOperationConst, iterator_range, reversed_iterator_range};
use crate::src::base::vector::ConstVector;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::turboshaft::graph::{Block, Graph, OperationIterator};
use crate::src::compiler::turboshaft::index::{
    Any, BlockIndex, OpIndex, UntaggedUnion, UntaggedUnionFloat32, UntaggedUnionWord32,
};
use crate::src::compiler::turboshaft::operations::{
    CallOp, ChangeOp, ComparisonOp, ConstantOp, ConstantOpKind, DidntThrowOp, LoadOp, Opcode, Operation, OperationT,
    ParameterOp, PhiOp, ProjectionOp, ShiftOp, StoreOp, TaggedBitcastOp, TaggedBitcastOpKind, WordBinopOp,
};
use crate::src::compiler::turboshaft::representations::{
    MaybeRegisterRepresentation, RegisterRepresentation, WordRepresentation, eq, maybe_register_representation_enum,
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

impl DecompressionAnalyzer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *const Graph, phase_zone: *mut Zone, is_wasm: bool) {
        (*this).graph = graph;
        (*this).phase_zone = phase_zone;
        (*this).is_wasm = is_wasm;
        (*this).needs_decompression =
            FixedOpIndexSidetable::<u8>::new_u8(Graph::op_id_count(graph) as usize, phase_zone, graph);
        (*this).candidates = ZoneVector::<OpIndex>::new(phase_zone);
        ZoneVector::<OpIndex>::reserve(&raw mut (*this).candidates, (Graph::op_id_count(graph) / 8) as usize);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let mut next_block_id = Graph::block_count((*this).graph).wrapping_sub(1) as i32;
        while next_block_id >= 0 {
            let block_index = BlockIndex::with_id(next_block_id as u32);
            next_block_id = next_block_id.wrapping_sub(1);
            let block = Graph::get_block_index_const((*this).graph, block_index);
            if Block::is_loop(block) {
                Self::process_block_is_loop(this, block, &raw mut next_block_id);
            } else {
                Self::process_block_no_is_loop(this, block, &raw mut next_block_id);
            }
        }
    }

    #[inline]
    pub unsafe fn needs_decompression(this: *mut Self, op: OpIndex) -> bool {
        *FixedOpIndexSidetable::<u8>::index(&raw mut (*this).needs_decompression, op) != 0
    }

    #[inline]
    pub unsafe fn needs_decompression_operation(this: *mut Self, op: *const Operation) -> bool {
        Self::needs_decompression(this, Graph::index((*this).graph, op))
    }

    #[inline]
    pub unsafe fn mark_as_needs_decompression(this: *mut Self, op: OpIndex) -> bool {
        let p = FixedOpIndexSidetable::<u8>::index(&raw mut (*this).needs_decompression, op);
        *p = true as u8;
        *p != 0
    }

    #[inline]
    pub unsafe fn process_block_no_is_loop(this: *mut Self, block: *const Block, next_block_id: *mut i32) {
        let range = reversed_iterator_range::<
            *const iterator_range<OperationIterator<*const Graph>>,
            OperationIterator<*const Graph>,
        >(&Graph::operations_const((*this).graph, block));
        let mut begin = IteratorRangeOperationOperationConst::begin_2(&raw const range);
        let end = IteratorRangeOperationOperationConst::end_2(&raw const range);
        while ne_operation::<*const Graph>(begin, end) {
            let op = begin.deref_7::<*const Operation>();
            Self::process_operation(this, op);
            reverse_iterator::<OperationIterator<*const Graph>>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn process_block_is_loop(this: *mut Self, block: *const Block, next_block_id: *mut i32) {
        let range = reversed_iterator_range::<
            *const iterator_range<OperationIterator<*const Graph>>,
            OperationIterator<*const Graph>,
        >(&Graph::operations_const((*this).graph, block));
        let mut begin = IteratorRangeOperationOperationConst::begin_2(&raw const range);
        let end = IteratorRangeOperationOperationConst::end_2(&raw const range);
        while ne_operation::<*const Graph>(begin, end) {
            let op = begin.deref_7::<*const Operation>();
            if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(op)
                && Self::needs_decompression_operation(this, op)
            {
                let phi = Operation::cast_const::<PhiOp>(op);
                if !Self::needs_decompression(this, PhiOp::back_edge(phi).base) {
                    let backedge = Block::last_predecessor(block);
                    *next_block_id = (*next_block_id).max(Block::index(backedge).id() as i32);
                }
            }
            Self::process_operation(this, op);
            reverse_iterator::<OperationIterator<*const Graph>>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn try_get_wasm_call(this: *const Self, maybe_didnt_throw: OpIndex) -> *const CallOp {
        let didnt_throw = Operation::try_cast::<DidntThrowOp, { OperationT::<DidntThrowOp>::OPCODE as u8 }>(
            Graph::get((*this).graph, maybe_didnt_throw),
        );
        if !didnt_throw.is_null() {
            let call = Operation::try_cast::<CallOp, { OperationT::<CallOp>::OPCODE as u8 }>(Graph::get(
                (*this).graph,
                DidntThrowOp::throwing_operation(didnt_throw),
            ));
            if !call.is_null() {
                if CallDescriptor::is_any_wasm_function_call((*(*call).descriptor).descriptor) {
                    return call;
                }
            }
        }
        std::ptr::null::<CallOp>()
    }
}

impl rt::Destroy for DecompressionAnalyzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecompressionAnalyzer) { DecompressionAnalyzer::destroy(this) }
}

impl DecompressionAnalyzer {
    pub unsafe fn process_operation(this: *mut Self, op: *const Operation) {
        match (*op).opcode {
            Opcode::Store => {
                let store = Operation::cast_const::<StoreOp>(op);
                Self::mark_as_needs_decompression(this, StoreOp::base(store));
                if StoreOp::index(store).base.valid() {
                    Self::mark_as_needs_decompression(this, StoreOp::index(store).value());
                }
                if !(*store).stored_rep.is_compressible_tagged() {
                    Self::mark_as_needs_decompression(this, StoreOp::value(store));
                }
            }
            Opcode::FrameState => {
                // The deopt code knows how to handle compressed inputs.
            }
            Opcode::MakeTuple => {
                // MakeTupleOp is not a real user, so it shouldn't mark its inputs as
                // needing decompression.
            }
            Opcode::Phi => {
                // Replicate the phi's state for its inputs.
                let phi = Operation::cast_const::<PhiOp>(op);
                if Self::needs_decompression_operation(this, op) {
                    let range = OperationT::<PhiOp>::inputs_const(phi as *const OperationT<PhiOp>);
                    for input in rt::values(range.begin(), range.end()) {
                        Self::mark_as_needs_decompression(this, input);
                    }
                } else {
                    ZoneVector::<OpIndex>::push_back_move(
                        &raw mut (*this).candidates,
                        &mut Graph::index((*this).graph, op),
                    );
                }
            }
            Opcode::Comparison => {
                let comp = Operation::cast_const::<ComparisonOp>(op);
                if eq((*comp).rep.base, WordRepresentation::word64().base.base) {
                    Self::mark_as_needs_decompression(this, ComparisonOp::left::<Any>(comp).base);
                    Self::mark_as_needs_decompression(this, ComparisonOp::right::<Any>(comp).base);
                }
            }
            Opcode::WordBinop => {
                let binary_op = Operation::cast_const::<WordBinopOp>(op);
                if eq((*binary_op).rep.base.base, WordRepresentation::word64().base.base) {
                    Self::mark_as_needs_decompression(this, WordBinopOp::left(binary_op).base);
                    Self::mark_as_needs_decompression(this, WordBinopOp::right(binary_op).base);
                }
            }
            Opcode::Shift => {
                let shift_op = Operation::cast_const::<ShiftOp>(op);
                if eq((*shift_op).rep.base.base, WordRepresentation::word64().base.base) {
                    Self::mark_as_needs_decompression(this, ShiftOp::left::<UntaggedUnionWord32>(shift_op).base);
                }
            }
            Opcode::Change => {
                let change = Operation::cast_const::<ChangeOp>(op);
                if eq((*change).to.base, WordRepresentation::word64().base.base)
                    && Self::needs_decompression_operation(this, op)
                {
                    Self::mark_as_needs_decompression(
                        this,
                        ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(change).base,
                    );
                }
            }
            Opcode::TaggedBitcast => {
                let bitcast = Operation::cast_const::<TaggedBitcastOp>(op);
                if !matches!((*bitcast).kind, TaggedBitcastOpKind::Smi) && Self::needs_decompression_operation(this, op)
                {
                    Self::mark_as_needs_decompression(this, TaggedBitcastOp::input(bitcast));
                } else {
                    ZoneVector::<OpIndex>::push_back_move(
                        &raw mut (*this).candidates,
                        &mut Graph::index((*this).graph, op),
                    );
                }
            }
            Opcode::Constant => {
                if !Self::needs_decompression_operation(this, op) {
                    ZoneVector::<OpIndex>::push_back_move(
                        &raw mut (*this).candidates,
                        &mut Graph::index((*this).graph, op),
                    );
                }
            }
            Opcode::Load => {
                if !Self::needs_decompression_operation(this, op) {
                    ZoneVector::<OpIndex>::push_back_move(
                        &raw mut (*this).candidates,
                        &mut Graph::index((*this).graph, op),
                    );
                }
                let load = Operation::cast_const::<LoadOp>(op);
                if !LoadOp::index(load).base.valid()
                    && (*Graph::get((*this).graph, LoadOp::base(load))).saturated_use_count.is(1)
                {
                    // On x64, if the Index is invalid, we can rely on complex addressing
                    // mode to decompress the base, and can thus keep it compressed.
                    // We only do this if the use-count of the base is 1, in order to avoid
                    // having to decompress multiple time the same value.
                    Self::mark_addressing_base(this, LoadOp::base(load));
                } else {
                    Self::mark_as_needs_decompression(this, LoadOp::base(load));
                    if LoadOp::index(load).base.valid() {
                        Self::mark_as_needs_decompression(this, LoadOp::index(load).value());
                    }
                }
            }
            Opcode::Parameter => 'switch: {
                if !(*this).is_wasm {
                    break 'switch;
                }
                let param = Operation::cast_const::<ParameterOp>(op);
                // Parameter 0 is the Wasm instance data in trusted space, which uses a
                // different cage base and must not be decompressed.
                if eq((*param).rep.base, RegisterRepresentation::tagged().base)
                    && (*param).parameter_index > 0
                    && !Self::needs_decompression_operation(this, op)
                {
                    ZoneVector::<OpIndex>::push_back_move(
                        &raw mut (*this).candidates,
                        &mut Graph::index((*this).graph, op),
                    );
                }
            }
            Opcode::DidntThrow => 'switch: {
                if !Self::try_get_wasm_call(this, Graph::index((*this).graph, op)).is_null() {
                    if Operation::outputs_rep(op).size() == 1
                        && eq((*Operation::outputs_rep(op).index(0)).base, RegisterRepresentation::tagged().base)
                        && !Self::needs_decompression_operation(this, op)
                    {
                        ZoneVector::<OpIndex>::push_back_move(
                            &raw mut (*this).candidates,
                            &mut Graph::index((*this).graph, op),
                        );
                    }
                    break 'switch;
                }
                let range = Operation::inputs(op);
                for input in rt::values(range.begin(), range.end()) {
                    Self::mark_as_needs_decompression(this, input);
                }
            }
            Opcode::Projection => 'switch: {
                let proj = Operation::cast_const::<ProjectionOp>(op);
                if !Self::try_get_wasm_call(this, ProjectionOp::input(proj).base).is_null() {
                    if eq((*proj).rep.base, RegisterRepresentation::tagged().base)
                        && !Self::needs_decompression_operation(this, op)
                    {
                        ZoneVector::<OpIndex>::push_back_move(
                            &raw mut (*this).candidates,
                            &mut Graph::index((*this).graph, op),
                        );
                    }
                    break 'switch;
                }
                let range = Operation::inputs(op);
                for input in rt::values(range.begin(), range.end()) {
                    Self::mark_as_needs_decompression(this, input);
                }
            }
            _ => {
                let range = Operation::inputs(op);
                for input in rt::values(range.begin(), range.end()) {
                    Self::mark_as_needs_decompression(this, input);
                }
            }
        }
    }

    /// Checks if {base_idx} (which should be the base of a LoadOp) can be kept
    /// compressed and decompressed using complex addressing mode. If not, marks it
    /// as needing decompressiong.
    pub unsafe fn mark_addressing_base(this: *mut Self, base_idx: OpIndex) {
        let base = Graph::get((*this).graph, base_idx);
        let load = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(base);
        if !load.is_null() && (*load).loaded_rep.is_compressible_tagged() {
            // We can keep {load} (the base) as compressed and untag with complex
            // addressing mode.
            return;
        }
        if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(base) {
            let mut keep_compressed = true;
            let range = Operation::inputs(base);
            for input_idx in rt::values(range.begin(), range.end()) {
                let input = Graph::get((*this).graph, input_idx);
                if !Operation::is::<{ OperationT::<LoadOp>::OPCODE as u8 }>(input)
                    || !Operation::is_only_user_of(base, input, (*this).graph)
                    || !(*Operation::cast_const::<LoadOp>(input)).loaded_rep.is_compressible_tagged()
                {
                    keep_compressed = false;
                    break;
                }
            }
            if keep_compressed {
                return;
            }
        }
        Self::mark_as_needs_decompression(this, base_idx);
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
pub unsafe fn run_decompression_optimization(graph: *mut Graph, phase_zone: *mut Zone, is_wasm: bool) {
    rt::object!(analyzer = DecompressionAnalyzer::construct(graph, phase_zone, is_wasm));
    DecompressionAnalyzer::run(analyzer);
    for op_idx in rt::values(
        ZoneVector::<OpIndex>::begin(&raw mut (*analyzer).candidates),
        ZoneVector::<OpIndex>::end(&raw mut (*analyzer).candidates),
    ) {
        let op = Graph::get_mut(graph, op_idx);
        if DecompressionAnalyzer::needs_decompression_operation(analyzer, op) {
            continue;
        }
        match (*op).opcode {
            Opcode::Constant => {
                let constant = Operation::cast::<ConstantOp>(op);
                if matches!((*constant).kind, ConstantOpKind::HeapObject) {
                    (*constant).kind = ConstantOpKind::CompressedHeapObject;
                }
            }
            Opcode::Phi => {
                let phi = Operation::cast::<PhiOp>(op);
                if eq((*phi).rep.base, RegisterRepresentation::tagged().base) {
                    (*phi).rep = RegisterRepresentation::compressed();
                }
            }
            Opcode::Load => {
                let load = Operation::cast::<LoadOp>(op);
                if (*load).loaded_rep.is_compressible_tagged() {
                    (*load).result_rep = RegisterRepresentation::compressed();
                }
            }
            Opcode::TaggedBitcast => {
                let bitcast = Operation::cast::<TaggedBitcastOp>(op);
                if eq((*bitcast).from.base, RegisterRepresentation::tagged().base)
                    && (eq((*bitcast).to.base, RegisterRepresentation::word_ptr().base)
                        || matches!((*bitcast).kind, TaggedBitcastOpKind::Smi))
                {
                    (*bitcast).from = RegisterRepresentation::compressed();
                    (*bitcast).to = RegisterRepresentation::word32();
                }
            }
            Opcode::Parameter => {
                let param = Operation::cast::<ParameterOp>(op);
                (*param).rep = RegisterRepresentation::compressed();
            }
            Opcode::DidntThrow => {
                let didnt_throw = Operation::cast::<DidntThrowOp>(op);
                (*didnt_throw).results_rep = COMPRESSED_REPS.p();
            }
            Opcode::Projection => {
                let proj = Operation::cast::<ProjectionOp>(op);
                (*proj).rep = RegisterRepresentation::compressed();
            }
            _ => {}
        }
    }
}

pub const COMPRESSED_REP: RegisterRepresentation = RegisterRepresentation {
    base: MaybeRegisterRepresentation { value: maybe_register_representation_enum::COMPRESSED },
};

pub static COMPRESSED_REP_STATIC: rt::Const<RegisterRepresentation> = rt::Const::new(COMPRESSED_REP);

pub static COMPRESSED_REPS: rt::Const<ConstVector<RegisterRepresentation>> =
    rt::Const::new(ConstVector::<RegisterRepresentation> {
        span: span::<RegisterRepresentation, *const RegisterRepresentation> {
            __data: COMPRESSED_REP_STATIC.p(),
            __size: 1,
            _of: std::marker::PhantomData,
        },
    });
