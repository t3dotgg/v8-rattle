// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/decompression-optimization.cc

use crate::lib::iterator::ne_operation;
use crate::lib::span::span;
use crate::src::base::iterator::{iterator_range, reversed_iterator_range};
use crate::src::base::vector::Vector;
use crate::src::compiler::turboshaft::graph::{Block, Graph, OperationIterator};
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, OpIndex, Untagged, Word};
use crate::src::compiler::turboshaft::operations::{
    CallOp, ChangeOp, ComparisonOp, ConstantOp, ConstantOpKind, DidntThrowOp, LoadOp, Opcode, Operation, OperationT,
    ParameterOp, PhiOp, ProjectionOp, ShiftOp, StoreOp, TaggedBitcastOp, TaggedBitcastOpKind, WordBinopOp,
};
use crate::src::compiler::turboshaft::representations::{
    MaybeRegisterRepresentation, RegisterRepresentation, WordRepresentation, eq, maybe_register_representation_enum,
};
use crate::src::compiler::turboshaft::sidetable::FixedOpIndexSidetable;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::flags::flags::FlagValues;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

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
    pub graph: Ptr<Graph>,
    pub phase_zone: Ptr<Zone>,
    pub is_wasm: bool,
    /// We use `uint8_t` instead of `bool` here to avoid the bitvector optimization
    /// of std::vector.
    pub needs_decompression: FixedOpIndexSidetable<u8>,
    pub candidates: ZoneVector<OpIndex>,
}

impl DecompressionAnalyzer {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<Graph>, phase_zone: Ptr<Zone>, is_wasm: bool) {
        self.m().graph = graph;
        self.m().phase_zone = phase_zone;
        self.m().is_wasm = is_wasm;
        self.m().needs_decompression =
            FixedOpIndexSidetable::<u8>::new_u8(graph.op_id_count() as usize, phase_zone, graph);
        self.m().candidates = ZoneVector::<OpIndex>::new(phase_zone);
        self.candidates.reserve((graph.op_id_count() / 8) as usize);
    }

    #[inline]
    pub unsafe fn run(&self) {
        let mut next_block_id = self.graph.block_count().wrapping_sub(1) as i32;
        while next_block_id >= 0 {
            let block_index = BlockIndex::with_id(next_block_id as u32);
            next_block_id = next_block_id.wrapping_sub(1);
            let block = self.graph.get_block_index(block_index);
            if block.is_loop() {
                self.process_block_is_loop(block, next_block_id.p());
            } else {
                self.process_block_no_is_loop(block, next_block_id.p());
            }
        }
    }

    #[inline]
    pub unsafe fn needs_decompression(&self, op: OpIndex) -> bool { *self.needs_decompression.index_mut(op) != 0 }

    #[inline]
    pub unsafe fn needs_decompression_operation(&self, op: Ptr<Operation>) -> bool {
        self.needs_decompression(self.graph.index(op))
    }

    #[inline]
    pub unsafe fn mark_as_needs_decompression(&self, op: OpIndex) -> bool {
        let p = self.needs_decompression.index_mut(op);
        *p.m() = true as u8;
        *p != 0
    }

    #[inline]
    pub unsafe fn process_block_no_is_loop(&self, block: Ptr<Block>, next_block_id: Ptr<i32>) {
        let range = reversed_iterator_range::<_, Ptr<iterator_range<OperationIterator>>>(Ptr::to(
            &mut self.graph.operations(block),
        ));
        let begin = range.begin();
        let end = range.end();
        while ne_operation(begin, end) {
            let op = begin.deref();
            self.process_operation(op);
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn process_block_is_loop(&self, block: Ptr<Block>, next_block_id: Ptr<i32>) {
        let range = reversed_iterator_range::<_, Ptr<iterator_range<OperationIterator>>>(Ptr::to(
            &mut self.graph.operations(block),
        ));
        let begin = range.begin();
        let end = range.end();
        while ne_operation(begin, end) {
            let op = begin.deref();
            if op.is::<{ OperationT::<PhiOp>::OPCODE as u8 }>() && self.needs_decompression_operation(op) {
                let phi = (*op).cast::<PhiOp>();
                if !self.needs_decompression(phi.back_edge().base) {
                    let backedge = block.last_predecessor();
                    *next_block_id.m() = (*next_block_id).max(backedge.index().id() as i32);
                }
            }
            self.process_operation(op);
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn try_get_wasm_call(&self, maybe_didnt_throw: OpIndex) -> Ptr<CallOp> {
        let didnt_throw =
            self.graph.get(maybe_didnt_throw).try_cast::<DidntThrowOp, { OperationT::<DidntThrowOp>::OPCODE as u8 }>();
        if !didnt_throw.is_null() {
            let call = self
                .graph
                .get(didnt_throw.throwing_operation())
                .try_cast::<CallOp, { OperationT::<CallOp>::OPCODE as u8 }>();
            if !call.is_null() {
                if call.descriptor.descriptor.is_any_wasm_function_call() {
                    return call;
                }
            }
        }
        Ptr::null()
    }
}

impl rt::Destroy for DecompressionAnalyzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecompressionAnalyzer) { DecompressionAnalyzer::destroy(&*this) }
}

impl DecompressionAnalyzer {
    pub unsafe fn process_operation(&self, op: Ptr<Operation>) {
        match op.opcode {
            Opcode::Store => {
                let store = (*op).cast::<StoreOp>();
                if !store.index().valid()
                    && matches!(store.write_barrier, WriteBarrierKind::NoWriteBarrier)
                    && !FlagValues::ENABLE_UNCONDITIONAL_WRITE_BARRIERS.to_value()
                {
                    // The write barrier would need the decompressed base.
                    self.mark_addressing_base(store.base());
                } else {
                    self.mark_as_needs_decompression(store.base());
                    if store.index().valid() {
                        self.mark_as_needs_decompression(store.index().value());
                    }
                }
                if !store.stored_rep.is_compressible_tagged() {
                    self.mark_as_needs_decompression(store.value());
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
                let phi = (*op).cast::<PhiOp>();
                if self.needs_decompression_operation(op) {
                    let range = phi.inputs_phi_op();
                    for input in rt::values(range.begin(), range.end()) {
                        self.mark_as_needs_decompression(input);
                    }
                } else {
                    self.candidates.push_back(Ptr::to(&mut self.graph.index(op)));
                }
            }
            Opcode::Comparison => {
                let comp = (*op).cast::<ComparisonOp>();
                if eq(comp.rep.base, WordRepresentation::word64().base.base) {
                    self.mark_as_needs_decompression(comp.left::<Any>().base);
                    self.mark_as_needs_decompression(comp.right::<Any>().base);
                }
            }
            Opcode::WordBinop => {
                let binary_op = (*op).cast::<WordBinopOp>();
                if eq(binary_op.rep.base.base, WordRepresentation::word64().base.base) {
                    self.mark_as_needs_decompression(binary_op.left().base);
                    self.mark_as_needs_decompression(binary_op.right().base);
                }
            }
            Opcode::Shift => {
                let shift_op = (*op).cast::<ShiftOp>();
                if eq(shift_op.rep.base.base, WordRepresentation::word64().base.base) {
                    self.mark_as_needs_decompression(shift_op.left::<Word>().base);
                }
            }
            Opcode::Change => {
                let change = (*op).cast::<ChangeOp>();
                if eq(change.to.base, WordRepresentation::word64().base.base) && self.needs_decompression_operation(op)
                {
                    self.mark_as_needs_decompression(change.input::<Untagged>().base);
                }
            }
            Opcode::TaggedBitcast => {
                let bitcast = (*op).cast::<TaggedBitcastOp>();
                if !matches!(bitcast.kind, TaggedBitcastOpKind::Smi) && self.needs_decompression_operation(op) {
                    self.mark_as_needs_decompression(bitcast.input());
                } else {
                    self.candidates.push_back(Ptr::to(&mut self.graph.index(op)));
                }
            }
            Opcode::Constant => {
                if !self.needs_decompression_operation(op) {
                    self.candidates.push_back(Ptr::to(&mut self.graph.index(op)));
                }
            }
            Opcode::Load => {
                if !self.needs_decompression_operation(op) {
                    self.candidates.push_back(Ptr::to(&mut self.graph.index(op)));
                }
                let load = (*op).cast::<LoadOp>();
                if !load.index().valid() {
                    // On x64, if the Index is invalid, we can rely on complex addressing
                    // mode to decompress the base, and can thus keep it compressed. This
                    // costs one byte in each use, an instruction would cost 3 bytes.
                    self.mark_addressing_base(load.base());
                } else {
                    self.mark_as_needs_decompression(load.base());
                    if load.index().valid() {
                        self.mark_as_needs_decompression(load.index().value());
                    }
                }
            }
            Opcode::Parameter => 'switch: {
                if !self.is_wasm {
                    break 'switch;
                }
                let param = (*op).cast::<ParameterOp>();
                // Parameter 0 is the Wasm instance data in trusted space, which uses a
                // different cage base and must not be decompressed.
                if eq(param.rep.base, RegisterRepresentation::tagged().base)
                    && param.parameter_index > 0
                    && !self.needs_decompression_operation(op)
                {
                    self.candidates.push_back(Ptr::to(&mut self.graph.index(op)));
                }
            }
            Opcode::DidntThrow => 'switch: {
                if !self.try_get_wasm_call(self.graph.index(op)).is_null() {
                    if op.outputs_rep().size() == 1
                        && eq(op.outputs_rep().index(0).base, RegisterRepresentation::tagged().base)
                        && !self.needs_decompression_operation(op)
                    {
                        self.candidates.push_back(Ptr::to(&mut self.graph.index(op)));
                    }
                    break 'switch;
                }
                let range = op.inputs();
                for input in rt::values(range.begin(), range.end()) {
                    self.mark_as_needs_decompression(input);
                }
            }
            Opcode::Projection => 'switch: {
                let proj = (*op).cast::<ProjectionOp>();
                if !self.try_get_wasm_call(proj.input().base).is_null() {
                    if eq(proj.rep.base, RegisterRepresentation::tagged().base)
                        && !self.needs_decompression_operation(op)
                    {
                        self.candidates.push_back(Ptr::to(&mut self.graph.index(op)));
                    }
                    break 'switch;
                }
                let range = op.inputs();
                for input in rt::values(range.begin(), range.end()) {
                    self.mark_as_needs_decompression(input);
                }
            }
            _ => {
                let range = op.inputs();
                for input in rt::values(range.begin(), range.end()) {
                    self.mark_as_needs_decompression(input);
                }
            }
        }
    }

    /// Checks if {base_idx} (which should be the base of a LoadOp or StoreOp) can be
    /// kept compressed and decompressed using complex addressing mode. If not, marks
    /// it as needing decompressiong.
    pub unsafe fn mark_addressing_base(&self, base_idx: OpIndex) {
        // DCHECK(DECOMPRESS_POINTER_BY_ADDRESSING_MODE);
        let base = self.graph.get(base_idx);
        let load = base.try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>();
        if !load.is_null() && load.loaded_rep.is_compressible_tagged() {
            // We can keep {load} (the base) as compressed and untag with complex
            // addressing mode.
            return;
        }
        if base.is::<{ OperationT::<PhiOp>::OPCODE as u8 }>() {
            let mut keep_compressed = true;
            let range = base.inputs();
            for input_idx in rt::values(range.begin(), range.end()) {
                let input = self.graph.get(input_idx);
                if !input.is::<{ OperationT::<LoadOp>::OPCODE as u8 }>()
                    || !base.is_only_user_of(input, self.graph)
                    || !(*input).cast::<LoadOp>().loaded_rep.is_compressible_tagged()
                {
                    keep_compressed = false;
                    break;
                }
            }
            if keep_compressed {
                return;
            }
        }
        self.mark_as_needs_decompression(base_idx);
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
pub unsafe fn run_decompression_optimization(graph: Ptr<Graph>, phase_zone: Ptr<Zone>, is_wasm: bool) {
    rt::object!(analyzer = DecompressionAnalyzer::construct(graph, phase_zone, is_wasm));
    analyzer.run();
    for op_idx in rt::values(analyzer.candidates.begin_mut(), analyzer.candidates.end_mut()) {
        let op = graph.get_mut(op_idx);
        if analyzer.needs_decompression_operation(op) {
            continue;
        }
        match op.opcode {
            Opcode::Constant => {
                let constant = (*op).cast_mut::<ConstantOp>();
                if matches!(constant.kind, ConstantOpKind::HeapObject) {
                    constant.m().kind = ConstantOpKind::CompressedHeapObject;
                }
            }
            Opcode::Phi => {
                let phi = (*op).cast_mut::<PhiOp>();
                if eq(phi.rep.base, RegisterRepresentation::tagged().base) {
                    phi.m().rep = RegisterRepresentation::compressed();
                }
            }
            Opcode::Load => {
                let load = (*op).cast_mut::<LoadOp>();
                if load.loaded_rep.is_compressible_tagged() {
                    // DCHECK_EQ(load.result_rep, any_of(RegisterRepresentation::Tagged(), RegisterRepresentation::compressed()));
                    load.m().result_rep = RegisterRepresentation::compressed();
                }
            }
            Opcode::TaggedBitcast => {
                let bitcast = (*op).cast_mut::<TaggedBitcastOp>();
                if eq(bitcast.from.base, RegisterRepresentation::tagged().base)
                    && (eq(bitcast.to.base, RegisterRepresentation::word_ptr().base)
                        || matches!(bitcast.kind, TaggedBitcastOpKind::Smi))
                {
                    bitcast.m().from = RegisterRepresentation::compressed();
                    bitcast.m().to = RegisterRepresentation::word32();
                }
            }
            Opcode::Parameter => {
                rt::dcheck!(is_wasm);
                let param = (*op).cast_mut::<ParameterOp>();
                // DCHECK_EQ(param.rep, any_of(RegisterRepresentation::Tagged(), RegisterRepresentation::compressed()));
                param.m().rep = RegisterRepresentation::compressed();
            }
            Opcode::DidntThrow => {
                let didnt_throw = (*op).cast_mut::<DidntThrowOp>();
                // DCHECK_EQ(didnt_throw.outputs_rep().size(), 1);
                // DCHECK_EQ(didnt_throw.outputs_rep()[0], any_of(RegisterRepresentation::Tagged(),
                //     RegisterRepresentation::compressed()));
                didnt_throw.m().results_rep = COMPRESSED_REPS.p();
            }
            Opcode::Projection => {
                let proj = (*op).cast_mut::<ProjectionOp>();
                // DCHECK_EQ(proj.rep, any_of(RegisterRepresentation::Tagged(), RegisterRepresentation::compressed()));
                proj.m().rep = RegisterRepresentation::compressed();
            }
            _ => {}
        }
    }
}

pub const COMPRESSED_REP: RegisterRepresentation = RegisterRepresentation {
    base: MaybeRegisterRepresentation { value: maybe_register_representation_enum::COMPRESSED },
};

pub static COMPRESSED_REP_STATIC: rt::Const<RegisterRepresentation> = rt::Const::new(COMPRESSED_REP);

pub static COMPRESSED_REPS: rt::Const<Vector<RegisterRepresentation>> =
    rt::Const::new(Vector::<RegisterRepresentation> {
        span: span::<RegisterRepresentation> { __data: COMPRESSED_REP_STATIC.p(), __size: 1 },
    });
