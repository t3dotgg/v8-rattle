// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/decompression-optimization.cc

use crate::src::base::vector::Vector_const_RegisterRepresentation;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::operations::{
    CallOp, ChangeOp, ComparisonOp, ConstantOp, DidntThrowOp, LoadOp, Operation, OperationT_PhiOp, ParameterOp, PhiOp,
    ProjectionOp, ShiftOp, StoreOp, TaggedBitcastOp, WordBinopOp, constant_op_kind, opcode, tagged_bitcast_op_kind,
};
use crate::src::compiler::turboshaft::representations::{
    MaybeRegisterRepresentation, RegisterRepresentation, WordRepresentation, maybe_register_representation_enum,
    op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::FixedOpIndexSidetable_u8;
use crate::src::copies::base::iterator::{Reversed_21df, iterator_range_91e4};
use crate::src::copies::lib::__iterator::reverse_iterator::{op_ne_b269, reverse_iterator_1501};
use crate::src::copies::lib::span::span_const_RegisterRepresentation;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector_OpIndex;

// Analyze the uses of values to determine if a compressed value has any uses
// that need it to be decompressed. Since this analysis looks at uses, we
// iterate the graph backwards, updating the analysis state for the inputs of an
// operation. Due to loop phis, we need to compute a fixed-point. Therefore, we
// re-visit the loop if a loop phi backedge changes something. As a performance
// optimization, we keep track of operations (`candidates`) that need to be
// updated potentially, so that we don't have to walk the whole graph again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecompressionAnalyzer {
    pub graph: *const Graph,
    pub phase_zone: *mut Zone,
    pub is_wasm: bool,
    // We use `uint8_t` instead of `bool` here to avoid the bitvector optimization
    // of std::vector.
    pub needs_decompression: FixedOpIndexSidetable_u8,
    pub candidates: ZoneVector_OpIndex,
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
        (*this).needs_decompression =
            FixedOpIndexSidetable_u8::new(Graph::op_id_count(graph) as usize, phase_zone, graph);
        (*this).candidates = ZoneVector_OpIndex::new(phase_zone);
        ZoneVector_OpIndex::reserve(&raw mut (*this).candidates, (Graph::op_id_count(graph) / 8) as usize);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut next_block_id = Graph::block_count((*this).graph).wrapping_sub(1) as i32;
        while next_block_id >= 0 {
            let block_index = BlockIndex::new_u32(next_block_id as u32);
            next_block_id = next_block_id.wrapping_sub(1);
            let block: *const Block = Graph::Get_BlockIndex_const((*this).graph, block_index);
            if Block::IsLoop(block) {
                Self::ProcessBlock_1(this, block, &raw mut next_block_id);
            } else {
                Self::ProcessBlock_0(this, block, &raw mut next_block_id);
            }
        }
    }

    #[inline]
    pub unsafe fn NeedsDecompression(this: *mut Self, op: OpIndex) -> bool {
        *FixedOpIndexSidetable_u8::op_index(&raw mut (*this).needs_decompression, op) != 0
    }

    #[inline]
    pub unsafe fn NeedsDecompression_Operation_ref(this: *mut Self, op: *const Operation) -> bool {
        Self::NeedsDecompression(this, Graph::Index((*this).graph, op))
    }

    #[inline]
    pub unsafe fn MarkAsNeedsDecompression(this: *mut Self, op: OpIndex) -> bool {
        let p_1 = FixedOpIndexSidetable_u8::op_index(&raw mut (*this).needs_decompression, op);
        *p_1 = true as u8;
        *p_1 != 0
    }

    #[inline]
    pub unsafe fn ProcessBlock_0(this: *mut Self, block: *const Block, next_block_id: *mut i32) {
        let range_1 = Reversed_21df(&Graph::operations_const((*this).graph, block));
        let mut begin_1 = iterator_range_91e4::begin(&raw const range_1);
        let end_1 = iterator_range_91e4::end(&raw const range_1);
        while op_ne_b269(begin_1, end_1) {
            let op: *const Operation = begin_1.op_deref();
            Self::ProcessOperation(this, op);
            reverse_iterator_1501::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ProcessBlock_1(this: *mut Self, block: *const Block, next_block_id: *mut i32) {
        let range_1 = Reversed_21df(&Graph::operations_const((*this).graph, block));
        let mut begin_1 = iterator_range_91e4::begin(&raw const range_1);
        let end_1 = iterator_range_91e4::end(&raw const range_1);
        while op_ne_b269(begin_1, end_1) {
            let op: *const Operation = begin_1.op_deref();
            if Operation::Is_PhiOp(op) && Self::NeedsDecompression_Operation_ref(this, op) {
                let phi: *const PhiOp = Operation::Cast_PhiOp_const(op);
                if !Self::NeedsDecompression(this, PhiOp::back_edge(phi).base) {
                    let backedge = Block::LastPredecessor(block);
                    *next_block_id = (*next_block_id).max(Block::index(backedge).id() as i32);
                }
            }
            Self::ProcessOperation(this, op);
            reverse_iterator_1501::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn TryGetWasmCall(this: *const Self, maybe_didnt_throw: OpIndex) -> *const CallOp {
        let didnt_throw = Operation::TryCast_DidntThrowOp_const(Graph::Get_const((*this).graph, maybe_didnt_throw));
        if !didnt_throw.is_null() {
            let call = Operation::TryCast_CallOp_const(Graph::Get_const(
                (*this).graph,
                DidntThrowOp::throwing_operation(didnt_throw),
            ));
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
                let store: *const StoreOp = Operation::Cast_StoreOp_const(op);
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
                let phi: *const PhiOp = Operation::Cast_PhiOp_const(op);
                if Self::NeedsDecompression_Operation_ref(this, op) {
                    let range_1 = OperationT_PhiOp::inputs_const(phi as *const OperationT_PhiOp);
                    for input in rt::values(range_1.begin(), range_1.end()) {
                        Self::MarkAsNeedsDecompression(this, input);
                    }
                } else {
                    ZoneVector_OpIndex::internal_push_back_OpIndex_ref_4a945(
                        &raw mut (*this).candidates,
                        &mut Graph::Index((*this).graph, op),
                    );
                }
            }
            opcode::kComparison => {
                let comp: *const ComparisonOp = Operation::Cast_ComparisonOp_const(op);
                if op_eq_MaybeRegisterRepresentation((*comp).rep.base, WordRepresentation::Word64().base.base) {
                    Self::MarkAsNeedsDecompression(this, ComparisonOp::left_Any(comp).base);
                    Self::MarkAsNeedsDecompression(this, ComparisonOp::right_Any(comp).base);
                }
            }
            opcode::kWordBinop => {
                let binary_op: *const WordBinopOp = Operation::Cast_WordBinopOp_const(op);
                if op_eq_MaybeRegisterRepresentation((*binary_op).rep.base.base, WordRepresentation::Word64().base.base)
                {
                    Self::MarkAsNeedsDecompression(this, WordBinopOp::left_Word(binary_op).base);
                    Self::MarkAsNeedsDecompression(this, WordBinopOp::right_Word(binary_op).base);
                }
            }
            opcode::kShift => {
                let shift_op: *const ShiftOp = Operation::Cast_ShiftOp_const(op);
                if op_eq_MaybeRegisterRepresentation((*shift_op).rep.base.base, WordRepresentation::Word64().base.base)
                {
                    Self::MarkAsNeedsDecompression(this, ShiftOp::left_Word(shift_op).base);
                }
            }
            opcode::kChange => {
                let change: *const ChangeOp = Operation::Cast_ChangeOp_const(op);
                if op_eq_MaybeRegisterRepresentation((*change).to.base, WordRepresentation::Word64().base.base)
                    && Self::NeedsDecompression_Operation_ref(this, op)
                {
                    Self::MarkAsNeedsDecompression(this, ChangeOp::input_Untagged(change).base);
                }
            }
            opcode::kTaggedBitcast => {
                let bitcast: *const TaggedBitcastOp = Operation::Cast_TaggedBitcastOp_const(op);
                if (*bitcast).kind != tagged_bitcast_op_kind::kSmi && Self::NeedsDecompression_Operation_ref(this, op) {
                    Self::MarkAsNeedsDecompression(this, TaggedBitcastOp::input(bitcast));
                } else {
                    ZoneVector_OpIndex::internal_push_back_OpIndex_ref_4a945(
                        &raw mut (*this).candidates,
                        &mut Graph::Index((*this).graph, op),
                    );
                }
            }
            opcode::kConstant => {
                if !Self::NeedsDecompression_Operation_ref(this, op) {
                    ZoneVector_OpIndex::internal_push_back_OpIndex_ref_4a945(
                        &raw mut (*this).candidates,
                        &mut Graph::Index((*this).graph, op),
                    );
                }
            }
            opcode::kLoad => {
                if !Self::NeedsDecompression_Operation_ref(this, op) {
                    ZoneVector_OpIndex::internal_push_back_OpIndex_ref_4a945(
                        &raw mut (*this).candidates,
                        &mut Graph::Index((*this).graph, op),
                    );
                }
                let load: *const LoadOp = Operation::Cast_LoadOp_const(op);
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
                let param: *const ParameterOp = Operation::Cast_ParameterOp_const(op);
                // Parameter 0 is the Wasm instance data in trusted space, which uses a
                // different cage base and must not be decompressed.
                if op_eq_MaybeRegisterRepresentation((*param).rep.base, RegisterRepresentation::Tagged().base)
                    && (*param).parameter_index > 0
                    && !Self::NeedsDecompression_Operation_ref(this, op)
                {
                    ZoneVector_OpIndex::internal_push_back_OpIndex_ref_4a945(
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
                        ZoneVector_OpIndex::internal_push_back_OpIndex_ref_4a945(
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
                let proj: *const ProjectionOp = Operation::Cast_ProjectionOp_const(op);
                if !Self::TryGetWasmCall(this, ProjectionOp::input(proj).base).is_null() {
                    if op_eq_MaybeRegisterRepresentation((*proj).rep.base, RegisterRepresentation::Tagged().base)
                        && !Self::NeedsDecompression_Operation_ref(this, op)
                    {
                        ZoneVector_OpIndex::internal_push_back_OpIndex_ref_4a945(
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

    // Checks if {base_idx} (which should be the base of a LoadOp) can be kept
    // compressed and decompressed using complex addressing mode. If not, marks it
    // as needing decompressiong.
    pub unsafe fn MarkAddressingBase(this: *mut Self, base_idx: OpIndex) {
        let base: *const Operation = Graph::Get_const((*this).graph, base_idx);
        let load = Operation::TryCast_LoadOp_const(base);
        if !load.is_null() && (*load).loaded_rep.IsCompressibleTagged() {
            // We can keep {load} (the base) as compressed and untag with complex
            // addressing mode.
            return;
        }
        if Operation::Is_PhiOp(base) {
            let mut keep_compressed: bool = true;
            let range_1 = Operation::inputs(base);
            for input_idx in rt::values(range_1.begin(), range_1.end()) {
                let input: *const Operation = Graph::Get_const((*this).graph, input_idx);
                if !Operation::Is_LoadOp(input)
                    || !Operation::IsOnlyUserOf(base, input, (*this).graph)
                    || !(*Operation::Cast_LoadOp_const(input)).loaded_rep.IsCompressibleTagged()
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

// Instead of using `CopyingPhase`, we directly mutate the operations after
// the analysis. Doing it in-place is possible because we only modify operation
// options.
pub unsafe fn RunDecompressionOptimization(graph: *mut Graph, phase_zone: *mut Zone, is_wasm: bool) {
    let mut analyzer = rt::room!(DecompressionAnalyzer);
    DecompressionAnalyzer::ctor(&raw mut analyzer, graph, phase_zone, is_wasm);
    let _analyzer = rt::guard(&raw mut analyzer);
    DecompressionAnalyzer::Run(&raw mut analyzer);
    for op_idx in rt::values(
        ZoneVector_OpIndex::begin(&raw mut analyzer.candidates),
        ZoneVector_OpIndex::end(&raw mut analyzer.candidates),
    ) {
        let op: *mut Operation = Graph::Get(graph, op_idx);
        if DecompressionAnalyzer::NeedsDecompression_Operation_ref(&raw mut analyzer, op) {
            continue;
        }
        match (*op).opcode {
            opcode::kConstant => {
                let constant: *mut ConstantOp = Operation::Cast_ConstantOp(op);
                if (*constant).kind == constant_op_kind::kHeapObject {
                    (*constant).kind = constant_op_kind::kCompressedHeapObject;
                }
            }
            opcode::kPhi => {
                let phi: *mut PhiOp = Operation::Cast_PhiOp(op);
                if op_eq_MaybeRegisterRepresentation((*phi).rep.base, RegisterRepresentation::Tagged().base) {
                    (*phi).rep = RegisterRepresentation::Compressed();
                }
            }
            opcode::kLoad => {
                let load: *mut LoadOp = Operation::Cast_LoadOp(op);
                if (*load).loaded_rep.IsCompressibleTagged() {
                    (*load).result_rep = RegisterRepresentation::Compressed();
                }
            }
            opcode::kTaggedBitcast => {
                let bitcast: *mut TaggedBitcastOp = Operation::Cast_TaggedBitcastOp(op);
                if op_eq_MaybeRegisterRepresentation((*bitcast).from.base, RegisterRepresentation::Tagged().base)
                    && (op_eq_MaybeRegisterRepresentation((*bitcast).to.base, RegisterRepresentation::WordPtr().base)
                        || (*bitcast).kind == tagged_bitcast_op_kind::kSmi)
                {
                    (*bitcast).from = RegisterRepresentation::Compressed();
                    (*bitcast).to = RegisterRepresentation::Word32();
                }
            }
            opcode::kParameter => {
                let param: *mut ParameterOp = Operation::Cast_ParameterOp(op);
                (*param).rep = RegisterRepresentation::Compressed();
            }
            opcode::kDidntThrow => {
                let didnt_throw: *mut DidntThrowOp = Operation::Cast_DidntThrowOp(op);
                (*didnt_throw).results_rep = RunDecompressionOptimization_kCompressedReps.p();
            }
            opcode::kProjection => {
                let proj: *mut ProjectionOp = Operation::Cast_ProjectionOp(op);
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

pub static RunDecompressionOptimization_kCompressedReps: rt::Const<Vector_const_RegisterRepresentation> =
    rt::Const::new(Vector_const_RegisterRepresentation {
        span_: span_const_RegisterRepresentation {
            __data_: RunDecompressionOptimization_kCompressedRep_.p(),
            __size_: 1,
        },
    });
