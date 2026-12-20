// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-shuffle-reducer.cc, src/compiler/turboshaft/wasm-shuffle-reducer.h

use crate::experimental::redline::commands::minimize_command;
use crate::lib::algorithm::{all_of_wrap_iter, copy, copy_n, find_ptr___wrap_iter_5, max_element, none_of_wrap_iter};
use crate::lib::array::array;
use crate::lib::bit::bit_ceil;
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::hash_table::{HashConstIteratorOpIndexHashNodePtr, ne_hash_const_iterator};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter, reverse_iterator};
use crate::lib::optional::optional;
use crate::lib::span::span;
use crate::lib::unordered_map::{UnorderedMapOpIndexSimd128ReplaceLaneOp, UnorderedMapSimd128ReplaceLaneOp, eq};
use crate::lib::unordered_set::{UnorderedSetOpIndexOpIndexZoneAllocator, UnorderedSetOperation};
use crate::lib::utility::swap_ref;
use crate::src::base::iterator::{iterator_range, reversed_ref};
use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::{SmallVector, SmallVectorZoneAllocator};
use crate::src::codegen::machine_type::element_size_in_bytes;
use crate::src::common::globals::{SIMD128_HALF_SIZE, SIMD128_SIZE};
use crate::src::compiler::backend::simd_shuffle::{CanonicalShuffle, SimdShuffle};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, AssemblerWasmShuffleReducer, Construct, Destroy,
    EmitProjectionReducerWasmShuffleReducer, GraphEmitterWasmShuffleReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::{Graph, OpIndexIterator};
use crate::src::compiler::turboshaft::index::{BlockIndex, ConstOrVWord64, OpIndex, V, WordWithBits, ne};
use crate::src::compiler::turboshaft::operations::{
    LoadOp, Operation, OperationT, PhiOp, Simd128BinopOp, Simd128BinopOpKind, Simd128ExtractLaneOp,
    Simd128ExtractLaneOpKind, Simd128LaneMemoryOp, Simd128LaneMemoryOpMode, Simd128LoadPairDeinterleaveOpKind,
    Simd128ReduceOp, Simd128ReduceOpKind, Simd128ReplaceLaneOp, Simd128ReplaceLaneOpKind, Simd128ShiftOp,
    Simd128ShiftOpKind, Simd128ShuffleOp, Simd128ShuffleOpKind, Simd128TernaryOp, Simd128TernaryOpKind, Simd128UnaryOp,
    Simd128UnaryOpKind, cannot_swap_operations, cannot_swap_trapping_loads, should_skip_operation,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapterWasmShuffleReducer;
use crate::src::compiler::turboshaft::use_map::{Simd128UseMap, UseMap};
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::lib::algorithm::{copy_n_u8, min_element, transform_str};
use crate::src::copies::lib::iterator::ne_op_index_iterator;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::utils::utils::print_f;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    SmallZoneVector, ZoneUnorderedMapOpIndexSimd128ReplaceLaneOp, ZoneUnorderedMapSimd128ReplaceLaneOp,
    ZoneUnorderedSetOpIndex, ZoneUnorderedSetOperation, ZoneVector, ZoneVectorOperation,
};

// The aim of this reducer is to reduce the size of shuffles, by looking at
// what elements are required and we do this by looking at their users:
// - Simd128UnaryOp ConvertLow ops
// - Simd128BinaryOp ExtMulLow ops
// - Simd128ShuffleOps
// If a shuffle is only used by an operation which only reads the low half of
// shuffle input, then we can reduce the shuffle to one which shuffles fewer
// bytes. When multiple ConvertLow and/or ExtMulLow are chained, then the
// required width of the shuffle can be further reduced.
// If a shuffle is only used by a shuffle which only uses half of a shuffle
// input, that input shuffle can also reduced.
// If lower and upper shuffles are used between the widening and narrowing of
// two vectors whose elements are bytes or half-words, with equal shuffle and
// widening widths, equal signedness of the widening and narrowing instructions
// and the shuffles preserve whole widened lanes, this can be replaced with a
// mask operating on byte indices. The upper shuffle only operates on the upper
// half of the lanes that extend the signedness, causing the widen and narrow
// operations to be redundant too.

// Used by the analysis to search back from uses to their defs, looking for
// shuffles that could be reduced.

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShuffleSide {
    Left,
    Right,
}

#[inline]
pub unsafe fn in_range(byte_index: u8, side: ShuffleSide) -> bool {
    let left_lower: u8 = 0;
    let left_upper: u8 = 15;
    let right_lower: u8 = 16;
    let right_upper: u8 = 31;
    if matches!(side, ShuffleSide::Left) {
        byte_index >= left_lower && byte_index <= left_upper
    } else {
        byte_index >= right_lower && byte_index <= right_upper
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DemandedBytes {
    pub bytes: u8,
}

impl DemandedBytes {
    #[inline]
    pub unsafe fn low<const NUM_BYTES: u8>() -> Self { Self::new(NUM_BYTES) }

    #[inline]
    pub unsafe fn all() -> Self { Self::low::<16>() }

    #[inline]
    pub unsafe fn low_with_num_bytes(num_bytes: u8) -> Self {
        match num_bytes {
            1 => Self::low::<1>(),
            2 => Self::low::<2>(),
            4 => Self::low::<4>(),
            8 => Self::low::<8>(),
            16 => Self::low::<16>(),
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn low_from_total_bytes(total_bytes: u8) -> Self {
        Self::low_with_num_bytes(bit_ceil::<u8>(total_bytes))
    }

    #[inline]
    pub unsafe fn low_from_lane(bytes_per_lane: u8, lane_index: u8) -> Self {
        let total_bytes = bytes_per_lane.wrapping_mul(lane_index.wrapping_add(1));
        Self::low_from_total_bytes(total_bytes)
    }

    #[inline]
    pub unsafe fn low_from_max_shuffle_index(index: u8) -> Self {
        Self::low_with_num_bytes(bit_ceil::<u8>((1 + index as i32 % SIMD128_SIZE) as u8))
    }

    /// Halve the number of demanded low bytes, to a limit.
    #[inline]
    pub unsafe fn halve_with_limit(this: *mut Self, min_bytes: u8) {
        if (*this).bytes() <= min_bytes {
            return;
        }
        (*this).bytes >>= 1;
    }

    #[inline]
    pub unsafe fn max(this: *mut Self, demanded: Self) {
        if demanded.bytes() > (*this).bytes() {
            (*this).bytes = demanded.bytes();
        }
    }

    #[inline]
    pub unsafe fn widen_to_lane_boundary(this: *mut Self, bytes_per_lane: u8) {
        (*this).bytes = (*this).bytes.max(bytes_per_lane);
    }

    #[inline]
    pub unsafe fn is_low(self, num_bytes: u8) -> bool { self.bytes() == num_bytes }

    #[inline]
    pub unsafe fn is_all(self) -> bool { self.is_low(SIMD128_SIZE as u8) }

    #[inline]
    pub unsafe fn get_shuffle_kind(self) -> Simd128ShuffleOpKind {
        if self.is_low(1) {
            return Simd128ShuffleOpKind::I8x1;
        }
        if self.is_low(2) {
            return Simd128ShuffleOpKind::I8x2;
        }
        if self.is_low(4) {
            return Simd128ShuffleOpKind::I8x4;
        }
        if self.is_low(8) {
            return Simd128ShuffleOpKind::I8x8;
        }
        if self.is_low(16) {
            return Simd128ShuffleOpKind::I8x16;
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn bytes(self) -> u8 { self.bytes }

    #[inline]
    pub unsafe fn new(bytes: u8) -> Self { Self { bytes } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DemandedByteAnalysis {
    pub phase_zone: *mut Zone,
    pub input_graph: *const Graph,
    pub demanded_bytes: ZoneVectorOperation,
    pub to_revisit: ZoneVector<MultiUserBits>,
    pub visited: ZoneUnorderedSetOperation,
    pub demanded_limit_reached: bool,
    pub revisit_limit_reached: bool,
}

impl DemandedByteAnalysis {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneUnorderedSetOperation::destroy(&raw mut (*this).visited); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DemandState {
    pub bytes: DemandedBytes,
    pub pass_thru_depth: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiUserBits {
    pub op: *const Operation,
    pub demand: DemandState,
    pub num_users: u32,
}

impl MultiUserBits {
    #[inline]
    pub unsafe fn new(op: *const Operation, demand: DemandState, num_users: u32) -> Self {
        Self { op, demand, num_users }
    }

    #[inline]
    pub unsafe fn op(self) -> *const Operation { self.op }

    #[inline]
    pub unsafe fn demand(self) -> DemandState { self.demand }

    #[inline]
    pub unsafe fn num_users(self) -> u32 { self.num_users }

    #[inline]
    pub unsafe fn add(this: *mut Self, demand: DemandState) {
        DemandedBytes::max(&raw mut (*this).demand.bytes, demand.bytes);
        (*this).demand.pass_thru_depth = (*this).demand.pass_thru_depth.max(demand.pass_thru_depth);
        (*this).num_users = (*this).num_users.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn found_all_users(self) -> bool {
        !(*self.op()).saturated_use_count.is_saturated() && (*self.op()).saturated_use_count.is(self.num_users() as i32)
    }
}

impl DemandedByteAnalysis {
    pub const MAX_NUM_OPERATIONS: i32 = 300;

    pub const MAX_PASS_THRU_DEPTH: u8 = 8;
}

pub static UNARY_LOW_HALF_OPS: rt::Const<array<Simd128UnaryOpKind, 10>> =
    rt::Const::new(array::<Simd128UnaryOpKind, 10> {
        __elems: [
            Simd128UnaryOpKind::I16x8SConvertI8x16Low,
            Simd128UnaryOpKind::I16x8UConvertI8x16Low,
            Simd128UnaryOpKind::I32x4SConvertI16x8Low,
            Simd128UnaryOpKind::I32x4UConvertI16x8Low,
            Simd128UnaryOpKind::I64x2SConvertI32x4Low,
            Simd128UnaryOpKind::I64x2UConvertI32x4Low,
            Simd128UnaryOpKind::F32x4PromoteLowF16x8,
            Simd128UnaryOpKind::F64x2PromoteLowF32x4,
            Simd128UnaryOpKind::F64x2ConvertLowI32x4S,
            Simd128UnaryOpKind::F64x2ConvertLowI32x4U,
        ],
    });

pub static BINARY_LOW_HALF_OPS: rt::Const<array<Simd128BinopOpKind, 6>> =
    rt::Const::new(array::<Simd128BinopOpKind, 6> {
        __elems: [
            Simd128BinopOpKind::I16x8ExtMulLowI8x16S,
            Simd128BinopOpKind::I16x8ExtMulLowI8x16U,
            Simd128BinopOpKind::I32x4ExtMulLowI16x8S,
            Simd128BinopOpKind::I32x4ExtMulLowI16x8U,
            Simd128BinopOpKind::I64x2ExtMulLowI32x4S,
            Simd128BinopOpKind::I64x2ExtMulLowI32x4U,
        ],
    });

impl DemandedByteAnalysis {
    #[inline]
    pub unsafe fn is_unary_low_half_op(kind: Simd128UnaryOpKind) -> bool {
        !eq_wrap_iter_wrap_iter::<Simd128UnaryOpKind>(
            find_ptr___wrap_iter_5::<Simd128UnaryOpKind>(
                array::<Simd128UnaryOpKind, 10>::begin_const(UNARY_LOW_HALF_OPS.p()),
                array::<Simd128UnaryOpKind, 10>::end_const(UNARY_LOW_HALF_OPS.p()),
                kind,
            ),
            array::<Simd128UnaryOpKind, 10>::end_const(UNARY_LOW_HALF_OPS.p()),
        )
    }

    #[inline]
    pub unsafe fn is_binary_low_half_op(kind: Simd128BinopOpKind) -> bool {
        !eq_wrap_iter_wrap_iter::<Simd128BinopOpKind>(
            find_ptr___wrap_iter_5::<Simd128BinopOpKind>(
                array::<Simd128BinopOpKind, 6>::begin_const(BINARY_LOW_HALF_OPS.p()),
                array::<Simd128BinopOpKind, 6>::end_const(BINARY_LOW_HALF_OPS.p()),
                kind,
            ),
            array::<Simd128BinopOpKind, 6>::end_const(BINARY_LOW_HALF_OPS.p()),
        )
    }

    #[inline]
    pub unsafe fn is_unary_pass_thru_op(kind: Simd128UnaryOpKind) -> bool {
        FlagValues::FUTURE_WASM_SIMD_OPT.to_bool() && Simd128UnaryOp::is_lane_wise(kind)
    }

    #[inline]
    pub unsafe fn is_binary_pass_thru_op(kind: Simd128BinopOpKind) -> bool {
        FlagValues::FUTURE_WASM_SIMD_OPT.to_bool() && Simd128BinopOp::is_lane_wise(kind)
    }

    #[inline]
    pub unsafe fn is_shift_pass_thru_op(kind: Simd128ShiftOpKind) -> bool {
        FlagValues::FUTURE_WASM_SIMD_OPT.to_bool() && Simd128ShiftOp::is_lane_wise(kind)
    }

    #[inline]
    pub unsafe fn is_ternary_pass_thru_op(kind: Simd128TernaryOpKind) -> bool {
        FlagValues::FUTURE_WASM_SIMD_OPT.to_bool() && Simd128TernaryOp::is_lane_wise(kind)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, phase_zone: *mut Zone, input_graph: *const Graph) {
        (*this).phase_zone = phase_zone;
        (*this).input_graph = input_graph;
        (*this).demanded_bytes = ZoneVectorOperation::new((*this).phase_zone);
        (*this).to_revisit = ZoneVector::<MultiUserBits>::new((*this).phase_zone);
        ZoneUnorderedSetOperation::construct(&raw mut (*this).visited, (*this).phase_zone, 0);
        (*this).demanded_limit_reached = false;
        (*this).revisit_limit_reached = false;
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, node: OpIndex, demanded: DemandedBytes) {
        Self::add_demand_state(this, node, DemandState { bytes: demanded, pass_thru_depth: 0 });
    }

    #[inline]
    pub unsafe fn record_op(this: *mut Self, op: *const Operation, demanded: DemandedBytes) {
        Self::record_op_demand_state(this, op, DemandState { bytes: demanded, pass_thru_depth: 0 });
    }

    #[inline]
    pub unsafe fn add_op(this: *mut Self, op: *const Simd128UnaryOp, demanded: DemandedBytes) {
        Self::add_op_demand_state(this, op, DemandState { bytes: demanded, pass_thru_depth: 0 });
    }

    #[inline]
    pub unsafe fn add_op_simd128_binop_op(this: *mut Self, op: *const Simd128BinopOp, demanded: DemandedBytes) {
        Self::add_op_simd128_binop_op_demand_state(this, op, DemandState { bytes: demanded, pass_thru_depth: 0 });
    }

    #[inline]
    pub unsafe fn add_op_simd128_extract_lane_op(
        this: *mut Self,
        op: *const Simd128ExtractLaneOp,
        demanded: DemandedBytes,
    ) {
        Self::add_op_simd128_extract_lane_op_demand_state(
            this,
            op,
            DemandState { bytes: demanded, pass_thru_depth: 0 },
        );
    }

    #[inline]
    pub unsafe fn add_op_simd128_lane_memory_op(
        this: *mut Self,
        op: *const Simd128LaneMemoryOp,
        demanded: DemandedBytes,
    ) {
        Self::add_op_simd128_lane_memory_op_demand_state(this, op, DemandState { bytes: demanded, pass_thru_depth: 0 });
    }

    #[inline]
    pub unsafe fn demanded_bytes(this: *const Self) -> *const ZoneVectorOperation { &raw const (*this).demanded_bytes }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).input_graph }

    #[inline]
    pub unsafe fn visited(this: *const Self, op: *const Operation) -> bool {
        UnorderedSetOperation::count(&raw const (*this).visited.base, &raw const op) != 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleAnalyzer {
    pub phase_zone: *mut Zone,
    pub input_graph: *const Graph,
    pub demanded_byte_analysis: DemandedByteAnalysis,
    pub use_map: *mut Simd128UseMap,
    pub shuffles_to_shift: SmallZoneVector<ShuffleWindow, 8>,
    pub shuffles_to_read_shifted: SmallZoneVector<ShuffleWindow, 8>,
    pub load_lane_candidates: ZoneUnorderedMapSimd128ReplaceLaneOp,
    pub load_lanes: ZoneUnorderedMapOpIndexSimd128ReplaceLaneOp,
    pub even_64x2_shuffles: SmallZoneVector<*const Simd128ShuffleOp, 8>,
    pub odd_64x2_shuffles: SmallZoneVector<*const Simd128ShuffleOp, 8>,
    pub even_32x4_shuffles: SmallZoneVector<*const Simd128ShuffleOp, 8>,
    pub odd_32x4_shuffles: SmallZoneVector<*const Simd128ShuffleOp, 8>,
    pub even_16x8_shuffles: SmallZoneVector<*const Simd128ShuffleOp, 8>,
    pub odd_16x8_shuffles: SmallZoneVector<*const Simd128ShuffleOp, 8>,
    pub even_8x16_shuffles: SmallZoneVector<*const Simd128ShuffleOp, 8>,
    pub odd_8x16_shuffles: SmallZoneVector<*const Simd128ShuffleOp, 8>,
    pub deinterleave_load_candidates: SmallVector<DeinterleaveLoadCandidate, 8>,
    pub dot_candidate_nodes: ZoneUnorderedSetOpIndex,
    pub dot_candidates: SmallVector<DotCandidate, 4>,
    pub narrow_shuffle_candidates: SmallVector<NarrowShuffleCandidate, 4>,
}

impl WasmShuffleAnalyzer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<NarrowShuffleCandidate, 4>>::destroy(&raw mut (*this).narrow_shuffle_candidates);
        <SmallVector<DotCandidate, 4>>::destroy(&raw mut (*this).dot_candidates);
        ZoneUnorderedSetOpIndex::destroy(&raw mut (*this).dot_candidate_nodes);
        <SmallVector<DeinterleaveLoadCandidate, 8>>::destroy(&raw mut (*this).deinterleave_load_candidates);
        ZoneUnorderedMapOpIndexSimd128ReplaceLaneOp::destroy(&raw mut (*this).load_lanes);
        ZoneUnorderedMapSimd128ReplaceLaneOp::destroy(&raw mut (*this).load_lane_candidates);
        DemandedByteAnalysis::destroy(&raw mut (*this).demanded_byte_analysis);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeinterleaveLoadCandidate {
    pub kind: Simd128LoadPairDeinterleaveOpKind,
    pub left: *const LoadOp,
    pub right: *const LoadOp,
    pub even_shfop: *const Simd128ShuffleOp,
    pub odd_shfop: *const Simd128ShuffleOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowShuffleCandidate {
    pub narrow: OpIndex,
    pub left: OpIndex,
    pub right: OpIndex,
    pub shuffle: array<u8, 16>,
}

/// To represent a shuffle that has one, or more, shuffles as inputs, or a
/// shuffle that is used by another shuffle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShuffleWindow {
    pub shuffle: *const Simd128ShuffleOp,
    pub begin_index: u8,
    pub demanded: DemandedBytes,
}

impl ShuffleWindow {
    #[inline]
    pub unsafe fn new(shuffle: *const Simd128ShuffleOp, begin_index: u8, demanded: DemandedBytes) -> Self {
        Self { shuffle, begin_index, demanded }
    }

    /// Calculate DemandedBytes of the input from the span of indices that
    /// this shuffle uses.
    #[inline]
    pub unsafe fn input_demanded(self) -> DemandedBytes {
        // Check that the range covered by this window is exclusively reading from
        // either the left or right input.
        let input_msb = *max_element::<*const u8>(self.begin(), self.end());
        let span = input_msb.wrapping_sub(self.lowest_input_byte()).wrapping_add(1);
        DemandedBytes::low_from_total_bytes(span)
    }

    /// Demanded bytes of shuffle.
    #[inline]
    pub unsafe fn output_demanded(self) -> DemandedBytes { self.demanded }

    /// If LSB used byte of the input isn't 0 or 16, which would be the LSB of
    /// the left or right input, then the input shuffle will need to be shifted
    /// left.
    #[inline]
    pub unsafe fn input_requires_shift(self) -> bool { self.lowest_input_byte() as i32 % SIMD128_SIZE != 0 }

    #[inline]
    pub unsafe fn read_shifted(self, shuffle: *mut array<u8, 16>) {
        let base = if self.lowest_input_byte() as i32 >= SIMD128_SIZE { SIMD128_SIZE } else { 0i32 } as u8;
        let input_lsb = self.lowest_input_byte();
        transform_str(
            self.begin(),
            self.end(),
            array::<u8, 16>::begin(shuffle).add(self.begin_index() as isize),
            ReadShiftedClosure { base: &raw const base, input_lsb: &raw const input_lsb },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadShiftedClosure {
    pub base: *const u8,
    pub input_lsb: *const u8,
}

impl ReadShiftedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, original: u8) -> i32 {
        *(*this).base as i32 + original as i32 - *(*this).input_lsb as i32
    }
}

impl ShuffleWindow {
    #[inline]
    pub unsafe fn shift(self, shuffle: *mut array<u8, 16>) {
        copy_n_u8(
            array::<u8, 16>::begin(shuffle).add(self.begin_index() as isize),
            self.output_demanded().bytes(),
            array::<u8, 16>::begin(shuffle),
        );
    }

    /// The least-significant byte of the input which is used by the shuffle, in
    /// the inclusive range: 0-31.
    #[inline]
    pub unsafe fn lowest_input_byte(self) -> u8 { *min_element(self.begin(), self.end()) }

    /// Pointer to the beginning of the window.
    #[inline]
    pub unsafe fn begin(self) -> *const u8 {
        array::<u8, 16>::data_const(&raw const (*self.shuffle).shuffle).offset(self.begin_index() as isize)
    }

    /// Pointer to the past-the-end element of the window.
    #[inline]
    pub unsafe fn end(self) -> *const u8 {
        if self.begin_index() as i32 + self.output_demanded().bytes() as i32 >= SIMD128_SIZE {
            return array::<u8, 16>::data_const(&raw const (*self.shuffle()).shuffle).offset(SIMD128_SIZE as isize);
        }
        self.begin().offset(self.output_demanded().bytes() as isize)
    }

    /// The index into the shuffle byte array.
    #[inline]
    pub unsafe fn begin_index(self) -> u8 { self.begin_index }

    #[inline]
    pub unsafe fn shuffle(self) -> *const Simd128ShuffleOp { self.shuffle }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DotCandidate {
    pub dot: OpIndex,
    pub left: OpIndex,
    pub right: OpIndex,
}

/// Represents one candidate dot-product reduction rooted at an
/// I32x4AddReduce. The search walks backwards through a tree of i32x4_add,
/// Phi, and i32x4_dot_i8x16_s operations, collecting dots whose generated input
/// shuffles can be removed. For each discovered Dot we may remove the input
/// shuffles, which are introduced in the machine-optimization-reducer, because
/// we know that we have a partial sum and each addition can be performed in
/// any lane.
///
/// The use map is intentionally not needed during the backwards search. It is
/// created lazily only after the cheap search finds at least one dot, and is
/// then used to prove that all live uses of the discovered add/Phi/dot nodes
/// stay inside the reduction, except for I32x4AddReduce users.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleAnalyzerReduction {
    pub input_graph: *const Graph,
    /// The set of i32x4_dot_i8x16_s operations that we've previously discovered
    /// in a different search.
    pub existing_dot_candidates: *const ZoneUnorderedSetOpIndex,
    pub phase_zone: *mut Zone,
    /// All the operations that we've discovered during the search.
    pub visited: ZoneUnorderedSetOpIndex,
    /// All the operations that are considered a part of the reduction, which
    /// are: i32x4_add, i32x4_dot_i8x16_s and Phis.
    pub nodes: ZoneUnorderedSetOpIndex,
    /// The list of candidates that this search discovers.
    pub dot_candidates: SmallVector<DotCandidate, 2>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReductionSearchResult {
    Continue,
    Abort,
}

impl WasmShuffleAnalyzerReduction {
    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).input_graph }
}

impl WasmShuffleAnalyzer {
    #[inline]
    pub unsafe fn get_dot_candidate(this: *mut Self, node: OpIndex) -> optional<DotCandidate> {
        for candidate in rt::each(
            <SmallVector<DotCandidate, 4>>::begin(&raw mut (*this).dot_candidates),
            <SmallVector<DotCandidate, 4>>::end(&raw mut (*this).dot_candidates),
        ) {
            if (*candidate).dot.eq(node) {
                return optional::from_v_ref(*candidate);
            }
        }
        optional::new()
    }

    #[inline]
    pub unsafe fn get_narrow_shuffle_candidate(this: *const Self, node: OpIndex) -> optional<NarrowShuffleCandidate> {
        for candidate in rt::each(
            <SmallVector<NarrowShuffleCandidate, 4>>::begin_const(&raw const (*this).narrow_shuffle_candidates),
            <SmallVector<NarrowShuffleCandidate, 4>>::end_const(&raw const (*this).narrow_shuffle_candidates),
        ) {
            if (*candidate).narrow.eq(node) {
                return optional::from_v_3(candidate);
            }
        }
        optional::new()
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, phase_zone: *mut Zone, input_graph: *const Graph) {
        (*this).phase_zone = phase_zone;
        (*this).input_graph = input_graph;
        DemandedByteAnalysis::construct(
            &raw mut (*this).demanded_byte_analysis,
            (*this).phase_zone,
            (*this).input_graph,
        );
        (*this).use_map = std::ptr::null_mut::<Simd128UseMap>();
        SmallZoneVector::<ShuffleWindow, 8>::construct::<{ INLINE_SIZE_8 }>(
            &raw mut (*this).shuffles_to_shift,
            (*this).phase_zone,
        );
        SmallZoneVector::<ShuffleWindow, 8>::construct::<{ INLINE_SIZE_8 }>(
            &raw mut (*this).shuffles_to_read_shifted,
            (*this).phase_zone,
        );
        ZoneUnorderedMapSimd128ReplaceLaneOp::construct(&raw mut (*this).load_lane_candidates, (*this).phase_zone, 0);
        ZoneUnorderedMapOpIndexSimd128ReplaceLaneOp::construct(&raw mut (*this).load_lanes, (*this).phase_zone, 0);
        SmallZoneVector::<*const Simd128ShuffleOp, 8>::construct::<{ INLINE_SIZE_8 }>(
            &raw mut (*this).even_64x2_shuffles,
            (*this).phase_zone,
        );
        SmallZoneVector::<*const Simd128ShuffleOp, 8>::construct::<{ INLINE_SIZE_8 }>(
            &raw mut (*this).odd_64x2_shuffles,
            (*this).phase_zone,
        );
        SmallZoneVector::<*const Simd128ShuffleOp, 8>::construct::<{ INLINE_SIZE_8 }>(
            &raw mut (*this).even_32x4_shuffles,
            (*this).phase_zone,
        );
        SmallZoneVector::<*const Simd128ShuffleOp, 8>::construct::<{ INLINE_SIZE_8 }>(
            &raw mut (*this).odd_32x4_shuffles,
            (*this).phase_zone,
        );
        SmallZoneVector::<*const Simd128ShuffleOp, 8>::construct::<{ INLINE_SIZE_8 }>(
            &raw mut (*this).even_16x8_shuffles,
            (*this).phase_zone,
        );
        SmallZoneVector::<*const Simd128ShuffleOp, 8>::construct::<{ INLINE_SIZE_8 }>(
            &raw mut (*this).odd_16x8_shuffles,
            (*this).phase_zone,
        );
        SmallZoneVector::<*const Simd128ShuffleOp, 8>::construct::<{ INLINE_SIZE_8 }>(
            &raw mut (*this).even_8x16_shuffles,
            (*this).phase_zone,
        );
        SmallZoneVector::<*const Simd128ShuffleOp, 8>::construct::<{ INLINE_SIZE_8 }>(
            &raw mut (*this).odd_8x16_shuffles,
            (*this).phase_zone,
        );
        <SmallVector<DeinterleaveLoadCandidate, 8>>::construct_3(&raw mut (*this).deinterleave_load_candidates);
        ZoneUnorderedSetOpIndex::construct(&raw mut (*this).dot_candidate_nodes, (*this).phase_zone, 0);
        <SmallVector<DotCandidate, 4>>::construct_5(&raw mut (*this).dot_candidates);
        <SmallVector<NarrowShuffleCandidate, 4>>::construct_5(&raw mut (*this).narrow_shuffle_candidates);
    }

    #[inline]
    pub unsafe fn should_reduce(this: *const Self) -> bool {
        !ZoneVectorOperation::empty(DemandedByteAnalysis::demanded_bytes(&raw const (*this).demanded_byte_analysis))
            || !<SmallVector<DotCandidate, 4>>::empty(&raw const (*this).dot_candidates)
            || !<SmallVector<NarrowShuffleCandidate, 4>>::empty(&raw const (*this).narrow_shuffle_candidates)
            || !<SmallVector<DeinterleaveLoadCandidate, 8>>::empty(&raw const (*this).deinterleave_load_candidates)
            || !UnorderedMapSimd128ReplaceLaneOp::empty(&raw const (*this).load_lane_candidates.base)
            || !SmallVectorZoneAllocator::<ShuffleWindow, 8>::empty(&raw const (*this).shuffles_to_read_shifted.base)
            || !SmallVectorZoneAllocator::<ShuffleWindow, 8>::empty(&raw const (*this).shuffles_to_shift.base)
    }

    #[inline]
    pub unsafe fn ops_to_reduce(this: *const Self) -> *const ZoneVectorOperation {
        DemandedByteAnalysis::demanded_bytes(&raw const (*this).demanded_byte_analysis)
    }

    #[inline]
    pub unsafe fn get_demanded_bytes(this: *const Self, op: *const Operation) -> DemandedBytes {
        let range = Self::ops_to_reduce(this);
        for at_1 in rt::each(ZoneVectorOperation::begin_const(range), ZoneVectorOperation::end_const(range)) {
            let parts = at_1;
            let narrow_op = &raw const (*parts).first;
            let bytes = &raw const (*parts).second;
            if op == *narrow_op {
                return *bytes;
            }
        }
        DemandedBytes::all()
    }

    #[inline]
    pub unsafe fn add_load_lane_candidate(this: *mut Self, load: *const LoadOp, replace: *const Simd128ReplaceLaneOp) {
        *UnorderedMapSimd128ReplaceLaneOp::index(&raw mut (*this).load_lane_candidates.base, &raw const load) = replace;
    }

    #[inline]
    pub unsafe fn is_load_lane_candidate(this: *mut Self, op: *const LoadOp) -> optional<*const Simd128ReplaceLaneOp> {
        let it = UnorderedMapSimd128ReplaceLaneOp::find(&raw mut (*this).load_lane_candidates.base, &{ op });
        if !eq::<*const LoadOp, *const Simd128ReplaceLaneOp>(
            it,
            UnorderedMapSimd128ReplaceLaneOp::end(&raw mut (*this).load_lane_candidates.base),
        ) {
            return optional::from_v_ref((*it.arrow()).second);
        }
        optional::new_3()
    }

    #[inline]
    pub unsafe fn get_merged_load_replace_lane(this: *mut Self, op: *const Simd128ReplaceLaneOp) -> optional<OpIndex> {
        let it = UnorderedMapOpIndexSimd128ReplaceLaneOp::find(&raw mut (*this).load_lanes.base, &{ op });
        if !eq::<*const Simd128ReplaceLaneOp, OpIndex>(
            it,
            UnorderedMapOpIndexSimd128ReplaceLaneOp::end(&raw mut (*this).load_lanes.base),
        ) {
            return optional::from_v_ref((*it.arrow()).second);
        }
        optional::new()
    }

    #[inline]
    pub unsafe fn record_load_lane(this: *mut Self, replace: *const Simd128ReplaceLaneOp, load_lane: OpIndex) {
        *UnorderedMapOpIndexSimd128ReplaceLaneOp::index(&raw mut (*this).load_lanes.base, &raw const replace) =
            load_lane;
    }

    #[inline]
    pub unsafe fn find_shift_window(this: *const Self, shuffle: *const Simd128ShuffleOp) -> *const ShuffleWindow {
        for window in rt::each(
            SmallVectorZoneAllocator::<ShuffleWindow, 8>::begin_const(&raw const (*this).shuffles_to_shift.base),
            SmallVectorZoneAllocator::<ShuffleWindow, 8>::end_const(&raw const (*this).shuffles_to_shift.base),
        ) {
            if (*window).shuffle() == shuffle {
                return window;
            }
        }
        std::ptr::null::<ShuffleWindow>()
    }

    #[inline]
    pub unsafe fn is_shuffle_to_shift(this: *const Self, shuffle: *const Simd128ShuffleOp) -> bool {
        !Self::find_shift_window(this, shuffle).is_null()
    }

    #[inline]
    pub unsafe fn shuffles_to_shift(this: *const Self) -> *const SmallZoneVector<ShuffleWindow, 8> {
        &raw const (*this).shuffles_to_shift
    }

    #[inline]
    pub unsafe fn shuffles_to_read_shifted(ret: *mut SmallZoneVector<ShuffleWindow, 8>, this: *const Self) {
        SmallZoneVector::<ShuffleWindow, 8>::construct_copy(ret, &raw const (*this).shuffles_to_read_shifted);
    }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).input_graph }

    #[inline]
    pub unsafe fn get_other_shuffle_user(
        this: *const Self,
        left: *const LoadOp,
        right: *const LoadOp,
        shuffles: *const SmallZoneVector<*const Simd128ShuffleOp, 8>,
    ) -> optional<*const Simd128ShuffleOp> {
        for shuffle in rt::values(
            SmallVectorZoneAllocator::<*const Simd128ShuffleOp, 8>::begin_const(
                shuffles as *const SmallVectorZoneAllocator<*const Simd128ShuffleOp, 8>,
            ),
            SmallVectorZoneAllocator::<*const Simd128ShuffleOp, 8>::end_const(
                shuffles as *const SmallVectorZoneAllocator<*const Simd128ShuffleOp, 8>,
            ),
        ) {
            let shuffle_left = Operation::cast_const::<LoadOp>(Graph::get(
                Self::input_graph(this),
                Simd128ShuffleOp::left(shuffle).base,
            ));
            let shuffle_right = Operation::cast_const::<LoadOp>(Graph::get(
                Self::input_graph(this),
                Simd128ShuffleOp::right(shuffle).base,
            ));
            if shuffle_left == left && shuffle_right == right {
                return optional::from_v(shuffle);
            }
        }
        optional::new_3()
    }
}

impl rt::Destroy for WasmShuffleAnalyzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmShuffleAnalyzer) { WasmShuffleAnalyzer::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleReducer {
    pub base: EmitProjectionReducerWasmShuffleReducer,
    pub analyzer: *mut WasmShuffleAnalyzer,
    pub combined_loads: SmallVector<DeinterleaveLoad, 8>,
    pub deinterleave_load_shuffles: SmallVector<DeinterleaveLoadShuffle, 8>,
}

impl WasmShuffleReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EmitProjectionReducerWasmShuffleReducer::construct::<(), ()>(
            this as *mut EmitProjectionReducerWasmShuffleReducer,
        );
        (*this).analyzer = std::ptr::null_mut::<WasmShuffleAnalyzer>();
        <SmallVector<DeinterleaveLoad, 8>>::construct_3(&raw mut (*this).combined_loads);
        <SmallVector<DeinterleaveLoadShuffle, 8>>::construct_3(&raw mut (*this).deinterleave_load_shuffles);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<DeinterleaveLoadShuffle, 8>>::destroy(&raw mut (*this).deinterleave_load_shuffles);
        <SmallVector<DeinterleaveLoad, 8>>::destroy(&raw mut (*this).combined_loads);
        EmitProjectionReducerWasmShuffleReducer::destroy(this as *mut EmitProjectionReducerWasmShuffleReducer);
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmShuffleReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerWasmShuffleReducer
    }

    #[inline]
    pub unsafe fn analyze(this: *mut Self) {
        let data = AssemblerWasmShuffleReducer::data(Self::asm(this));
        if PipelineData::has_wasm_shuffle_analyzer(data) {
            (*this).analyzer = PipelineData::wasm_shuffle_analyzer(data);
        } else {
            let phase_zone = AssemblerWasmShuffleReducer::phase_zone(Self::asm(this));
            (*this).analyzer = Zone::make_wasm_shuffle_analyzer(
                phase_zone,
                phase_zone,
                AssemblerWasmShuffleReducer::input_graph(Self::asm(this)),
            );
            WasmShuffleAnalyzer::run((*this).analyzer);
        }
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_binop(
        this: *mut Self,
        ig_index: OpIndex,
        binop: *const Simd128BinopOp,
    ) -> OpIndex {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut maybe_dot = WasmShuffleAnalyzer::get_dot_candidate((*this).analyzer, ig_index);
            if maybe_dot.to_bool() {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmShuffleReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmShuffleReducer>>, V::<WordWithBits<128>>::from_op_index(GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, (*optional::<DotCandidate>::arrow_mut_2(&raw mut maybe_dot)).left, -1)), V::<WordWithBits<128>>::from_op_index(GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, (*optional::<DotCandidate>::arrow_mut_2(&raw mut maybe_dot)).right, -1)), Simd128BinopOpKind::I32x4DotI8x16S).base;
            }
            let maybe_shuffle = WasmShuffleAnalyzer::get_narrow_shuffle_candidate((*this).analyzer, ig_index);
            if optional::<NarrowShuffleCandidate>::to_bool_2(&raw const maybe_shuffle) {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmShuffleReducer>>::simd128_shuffle_u8(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmShuffleReducer>>, V::<WordWithBits<128>>::from_op_index(GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, (*optional::<NarrowShuffleCandidate>::arrow(&raw const maybe_shuffle)).left, -1)), V::<WordWithBits<128>>::from_op_index(GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, (*optional::<NarrowShuffleCandidate>::arrow(&raw const maybe_shuffle)).right, -1)), Simd128ShuffleOpKind::I8x16, (*optional::<NarrowShuffleCandidate>::arrow(&raw const maybe_shuffle)).shuffle).base;
            }
        }
        UniformReducerAdapterWasmShuffleReducer::reduce_input_graph_simd128_binop(
            this as *mut UniformReducerAdapterWasmShuffleReducer,
            ig_index,
            binop,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_replace_lane(
        this: *mut Self,
        ig_index: OpIndex,
        replace_lane: *const Simd128ReplaceLaneOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let mut load_lane = WasmShuffleAnalyzer::get_merged_load_replace_lane((*this).analyzer, replace_lane);
            if load_lane.to_bool() {
                return *optional::<OpIndex>::value_mut(&raw mut load_lane);
            }
        }
        UniformReducerAdapterWasmShuffleReducer::reduce_input_graph_simd128_replace_lane(
            this as *mut UniformReducerAdapterWasmShuffleReducer,
            ig_index,
            replace_lane,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load(this: *mut Self, ig_index: OpIndex, load: *const LoadOp) -> OpIndex {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut maybe_replace_lane = WasmShuffleAnalyzer::is_load_lane_candidate((*this).analyzer, load);
            if maybe_replace_lane.to_bool() {
                let replace_lane = *optional::<*const Simd128ReplaceLaneOp>::value_mut(&raw mut maybe_replace_lane);
                let og_into = GraphVisitor::<Self>::map_to_new_graph_v_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer(&raw mut (*Self::asm(this)).base_reducer_stack, Simd128ReplaceLaneOp::into(replace_lane), -1).base;
                if og_into.valid() {
                    let base = V::<WordWithBits<64>>::from_op_index(GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, LoadOp::base(load), -1));
                    let mut index: V<WordWithBits<64>>;
                    if LoadOp::index(load).has_value() {
                        index = V::<WordWithBits<64>>::from_op_index(GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, LoadOp::index(load).value(), -1));
                        if (*load).offset != 0 {
                            index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmShuffleReducer>>::word_ptr_add(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmShuffleReducer>>,
                                ConstOrVWord64::from_v(index),
                                ConstOrVWord64::new((*load).offset as usize),
                            );
                        }
                    } else {
                        index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmShuffleReducer>>::int_ptr_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmShuffleReducer>>,
                            (*load).offset as isize,
                        );
                    }
                    let lane_kind = Simd128LaneMemoryOp::lane_kind_from_bytes((*load).loaded_rep.size_in_bytes());
                    let load_lane =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmShuffleReducer>>::simd128_lane_memory(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmShuffleReducer>>,
                            base,
                            index,
                            V::<WordWithBits<128>>::from_op_index(og_into),
                            Simd128LaneMemoryOpMode::Load,
                            (*load).kind,
                            lane_kind,
                            (*replace_lane).lane,
                            0,
                        );
                    WasmShuffleAnalyzer::record_load_lane((*this).analyzer, replace_lane, load_lane);
                    return load_lane;
                }
            }
        }
        UniformReducerAdapterWasmShuffleReducer::reduce_input_graph_load(
            this as *mut UniformReducerAdapterWasmShuffleReducer,
            ig_index,
            load,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_shuffle(
        this: *mut Self,
        ig_index: OpIndex,
        shuffle: *const Simd128ShuffleOp,
    ) -> OpIndex {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if !matches!((*shuffle).kind, Simd128ShuffleOpKind::I8x16) {
                break 'no_change;
            }
            let og_left = GraphVisitor::<Self>::map_to_new_graph_v_simd128(
                &raw mut (*Self::asm(this)).base_reducer_stack,
                Simd128ShuffleOp::left(shuffle),
                -1,
            );
            let og_right = GraphVisitor::<Self>::map_to_new_graph_v_simd128(
                &raw mut (*Self::asm(this)).base_reducer_stack,
                Simd128ShuffleOp::right(shuffle),
                -1,
            );
            let mut shuffle_bytes = array::<u8, 16> { __elems: [0; 16] };
            copy::<__wrap_iter<*const u8>, __wrap_iter<*mut u8>, ()>(
                array::<u8, 16>::begin_const(&raw const (*shuffle).shuffle),
                array::<u8, 16>::end_const(&raw const (*shuffle).shuffle),
                array::<u8, 16>::begin(&raw mut shuffle_bytes),
            );
            let demanded_bytes =
                WasmShuffleAnalyzer::get_demanded_bytes((*this).analyzer, &raw const (*shuffle).base.base.base);
            let mut emit_new_shuffle = !demanded_bytes.is_low(SIMD128_SIZE as u8);
            // For the shuffles that have shifted shuffles as operands, we need to
            // update the shuffle to read from the LSBs.
            {
                rt::local!(SmallZoneVector<ShuffleWindow, 8>, range = WasmShuffleAnalyzer::shuffles_to_read_shifted((*this).analyzer));
                for shuffle_window in rt::each(
                    SmallVectorZoneAllocator::<ShuffleWindow, 8>::begin_const(
                        range as *const SmallVectorZoneAllocator<ShuffleWindow, 8>,
                    ),
                    SmallVectorZoneAllocator::<ShuffleWindow, 8>::end_const(
                        range as *const SmallVectorZoneAllocator<ShuffleWindow, 8>,
                    ),
                ) {
                    if (*shuffle_window).shuffle() == shuffle {
                        // Update the shuffle bytes to read the shifted input.
                        (*shuffle_window).read_shifted(&raw mut shuffle_bytes);
                        emit_new_shuffle = true;
                    }
                }
            }
            // For 'shifted' shuffles, the ones that are operands to other shuffles,
            // we move the demanded elements into the LSBs. This must happen after
            // updating reads from shifted inputs, because a shuffle can itself be both
            // the output shuffle of an inner shuffle-of-shuffle reduction and the input
            // shuffle of an outer one.
            let range = WasmShuffleAnalyzer::shuffles_to_shift((*this).analyzer);
            for shuffle_window in rt::each(
                SmallVectorZoneAllocator::<ShuffleWindow, 8>::begin_const(
                    range as *const SmallVectorZoneAllocator<ShuffleWindow, 8>,
                ),
                SmallVectorZoneAllocator::<ShuffleWindow, 8>::end_const(
                    range as *const SmallVectorZoneAllocator<ShuffleWindow, 8>,
                ),
            ) {
                if (*shuffle_window).shuffle() == shuffle {
                    (*shuffle_window).shift(&raw mut shuffle_bytes);
                    emit_new_shuffle = true;
                }
            }
            if emit_new_shuffle {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmShuffleReducer>>::simd128_shuffle(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmShuffleReducer>>,
                    og_left,
                    og_right,
                    demanded_bytes.get_shuffle_kind(),
                    array::<u8, 16>::data(&raw mut shuffle_bytes),
                )
                .base;
            }
        }
        UniformReducerAdapterWasmShuffleReducer::reduce_input_graph_simd128_shuffle(
            this as *mut UniformReducerAdapterWasmShuffleReducer,
            ig_index,
            shuffle,
        )
    }
}

impl Construct<(), (), (), (), (), ()> for WasmShuffleReducer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { WasmShuffleReducer::construct(this) }
}

impl Destroy for WasmShuffleReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmShuffleReducer::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeinterleaveLoadShuffle {
    pub shuffle: *const Simd128ShuffleOp,
    pub og_index: OpIndex,
    pub result_index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeinterleaveLoad {
    pub load: *const LoadOp,
    pub og_index: OpIndex,
}

macro_rules! trace {
    ($a:expr, $a_2:expr, $a_3:expr) => {
        if (*crate::src::flags::flags::V8_FLAGS.p()).trace_wasm_simd_shuffle.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!($a_2, $a_3));
        }
    };
    ($a:expr, $a_2:expr) => {
        if (*crate::src::flags::flags::V8_FLAGS.p()).trace_wasm_simd_shuffle.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!($a_2));
        }
    };
    ($a:expr) => {
        if (*crate::src::flags::flags::V8_FLAGS.p()).trace_wasm_simd_shuffle.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!());
        }
    };
}
pub(crate) use trace;

impl DemandedByteAnalysis {
    pub unsafe fn add_demand_state(this: *mut Self, node: OpIndex, demand: DemandState) {
        let op = Graph::get(Self::input_graph(this), node);
        // We're trying to find out which SIMD bytes of op are used. If op has more
        // than a single user we will have to visit it multiple times. Both `Record`
        // methods will attempt to recursively add more operations.
        if (*op).saturated_use_count.is(1) {
            Self::record_op_demand_state(this, op, demand);
        } else {
            Self::record_partial_op(this, op, demand);
        }
    }

    pub unsafe fn add_op_demand_state(this: *mut Self, unop: *const Simd128UnaryOp, mut demand: DemandState) {
        if Self::visited(this, &raw const (*unop).base.base.base) {
            return;
        }
        UnorderedSetOperation::insert(&raw mut (*this).visited.base, &mut &raw const (*unop).base.base.base);
        if Self::is_unary_low_half_op((*unop).kind) {
            DemandedBytes::halve_with_limit(
                &raw mut demand.bytes,
                element_size_in_bytes(Simd128UnaryOp::input_element_rep(unop)) as u8,
            );
            Self::add_demand_state(this, Simd128UnaryOp::input(unop).base, demand);
        } else if Self::is_unary_pass_thru_op((*unop).kind) {
            if !Self::try_search_through_pass_thru(
                this,
                &raw const (*unop).base.base.base,
                &raw mut demand,
                element_size_in_bytes(Simd128UnaryOp::input_element_rep(unop)) as u8,
            ) {
                return;
            }
            Self::add_demand_state(this, Simd128UnaryOp::input(unop).base, demand);
        }
    }

    pub unsafe fn add_op_simd128_binop_op_demand_state(
        this: *mut Self,
        binop: *const Simd128BinopOp,
        mut demand: DemandState,
    ) {
        if Self::visited(this, &raw const (*binop).base.base.base) {
            return;
        }
        UnorderedSetOperation::insert(&raw mut (*this).visited.base, &mut &raw const (*binop).base.base.base);
        if Self::is_binary_low_half_op((*binop).kind) {
            DemandedBytes::halve_with_limit(
                &raw mut demand.bytes,
                element_size_in_bytes(Simd128BinopOp::input_element_rep(binop)) as u8,
            );
            Self::add_demand_state(this, Simd128BinopOp::left(binop).base, demand);
            Self::add_demand_state(this, Simd128BinopOp::right(binop).base, demand);
        } else if Self::is_binary_pass_thru_op((*binop).kind) {
            if !Self::try_search_through_pass_thru(
                this,
                &raw const (*binop).base.base.base,
                &raw mut demand,
                element_size_in_bytes(Simd128BinopOp::input_element_rep(binop)) as u8,
            ) {
                return;
            }
            Self::add_demand_state(this, Simd128BinopOp::left(binop).base, demand);
            Self::add_demand_state(this, Simd128BinopOp::right(binop).base, demand);
        }
    }

    pub unsafe fn add_op_simd128_extract_lane_op_demand_state(
        this: *mut Self,
        extract_op: *const Simd128ExtractLaneOp,
        mut demand: DemandState,
    ) {
        if Self::visited(this, &raw const (*extract_op).base.base.base) {
            return;
        }
        UnorderedSetOperation::insert(&raw mut (*this).visited.base, &mut &raw const (*extract_op).base.base.base);
        // F16 isn't supported yet because the element rep is Float32.
        if matches!((*extract_op).kind, Simd128ExtractLaneOpKind::F16x8) {
            return;
        }
        let elem_size = element_size_in_bytes(Simd128ExtractLaneOp::element_rep((*extract_op).kind)) as u8;
        demand.bytes = DemandedBytes::low_from_lane(elem_size, (*extract_op).lane);
        if (*V8_FLAGS.p()).trace_wasm_simd_shuffle.to_bool() {
            print_f(
                c"ExtractOp %d extracts lane %d, of size %d, so demands: %#04x\n".as_ptr(),
                rt::va!(
                    Graph::index(Self::input_graph(this), &raw const (*extract_op).base.base.base).id(),
                    (*extract_op).lane as i32,
                    elem_size as i32,
                    demand.bytes.bytes() as u32
                ),
            );
        }
        Self::add_demand_state(this, Simd128ExtractLaneOp::input(extract_op).base, demand);
    }

    pub unsafe fn add_op_simd128_lane_memory_op_demand_state(
        this: *mut Self,
        lane_op: *const Simd128LaneMemoryOp,
        mut demand: DemandState,
    ) {
        if Self::visited(this, &raw const (*lane_op).base.base.base) {
            return;
        }
        UnorderedSetOperation::insert(&raw mut (*this).visited.base, &mut &raw const (*lane_op).base.base.base);
        if matches!((*lane_op).mode, Simd128LaneMemoryOpMode::Store) {
            demand.bytes = DemandedBytes::low_from_lane(Simd128LaneMemoryOp::lane_size(lane_op), (*lane_op).lane);
            if (*V8_FLAGS.p()).trace_wasm_simd_shuffle.to_bool() {
                print_f(
                    c"LaneMemoryOp %d stores lane %d, of size %d, so demands: %#04x\n".as_ptr(),
                    rt::va!(
                        Graph::index(Self::input_graph(this), &raw const (*lane_op).base.base.base).id(),
                        (*lane_op).lane as i32,
                        Simd128LaneMemoryOp::lane_size(lane_op) as i32,
                        demand.bytes.bytes() as u32
                    ),
                );
            }
            Self::add_demand_state(this, Simd128LaneMemoryOp::value(lane_op), demand);
        }
    }

    pub unsafe fn add_op_simd128_shift_op(this: *mut Self, shiftop: *const Simd128ShiftOp, mut demand: DemandState) {
        if Self::visited(this, &raw const (*shiftop).base.base.base) {
            return;
        }
        UnorderedSetOperation::insert(&raw mut (*this).visited.base, &mut &raw const (*shiftop).base.base.base);
        if Self::is_shift_pass_thru_op((*shiftop).kind) {
            if !Self::try_search_through_pass_thru(
                this,
                &raw const (*shiftop).base.base.base,
                &raw mut demand,
                element_size_in_bytes(Simd128ShiftOp::input_element_rep(shiftop)) as u8,
            ) {
                return;
            }
            Self::add_demand_state(this, Simd128ShiftOp::input(shiftop).base, demand);
        }
    }

    pub unsafe fn add_op_simd128_ternary_op(
        this: *mut Self,
        ternary: *const Simd128TernaryOp,
        mut demand: DemandState,
    ) {
        if Self::visited(this, &raw const (*ternary).base.base.base) {
            return;
        }
        UnorderedSetOperation::insert(&raw mut (*this).visited.base, &mut &raw const (*ternary).base.base.base);
        if Self::is_ternary_pass_thru_op((*ternary).kind) {
            if !Self::try_search_through_pass_thru(
                this,
                &raw const (*ternary).base.base.base,
                &raw mut demand,
                element_size_in_bytes(Simd128TernaryOp::input_element_rep(ternary)) as u8,
            ) {
                return;
            }
            Self::add_demand_state(this, Simd128TernaryOp::first(ternary).base, demand);
            Self::add_demand_state(this, Simd128TernaryOp::second(ternary).base, demand);
            Self::add_demand_state(this, Simd128TernaryOp::third(ternary).base, demand);
        }
    }

    pub unsafe fn record_op_demand_state(this: *mut Self, op: *const Operation, mut demand: DemandState) {
        // Don't record it if we can't reduce it.
        if demand.bytes.is_all() {
            return;
        }
        let unop = Operation::try_cast::<Simd128UnaryOp, { OperationT::<Simd128UnaryOp>::OPCODE as u8 }>(op);
        if !unop.is_null() {
            Self::add_op_demand_state(this, unop, demand);
        } else {
            let binop = Operation::try_cast::<Simd128BinopOp, { OperationT::<Simd128BinopOp>::OPCODE as u8 }>(op);
            if !binop.is_null() {
                Self::add_op_simd128_binop_op_demand_state(this, binop, demand);
            } else {
                let shiftop = Operation::try_cast::<Simd128ShiftOp, { OperationT::<Simd128ShiftOp>::OPCODE as u8 }>(op);
                if !shiftop.is_null() {
                    Self::add_op_simd128_shift_op(this, shiftop, demand);
                } else {
                    let ternary =
                        Operation::try_cast::<Simd128TernaryOp, { OperationT::<Simd128TernaryOp>::OPCODE as u8 }>(op);
                    if !ternary.is_null() {
                        Self::add_op_simd128_ternary_op(this, ternary, demand);
                    } else {
                        let extract_op = Operation::try_cast::<
                            Simd128ExtractLaneOp,
                            { OperationT::<Simd128ExtractLaneOp>::OPCODE as u8 },
                        >(op);
                        if !extract_op.is_null() {
                            Self::add_op_simd128_extract_lane_op_demand_state(this, extract_op, demand);
                        } else {
                            let lane_op = Operation::try_cast::<
                                Simd128LaneMemoryOp,
                                { OperationT::<Simd128LaneMemoryOp>::OPCODE as u8 },
                            >(op);
                            if !lane_op.is_null() {
                                Self::add_op_simd128_lane_memory_op_demand_state(this, lane_op, demand);
                            } else {
                                let mut shuffle = Operation::try_cast::<
                                    Simd128ShuffleOp,
                                    { OperationT::<Simd128ShuffleOp>::OPCODE as u8 },
                                >(op);
                                if !shuffle.is_null() {
                                    if ZoneVectorOperation::size(&raw const (*this).demanded_bytes)
                                        < Self::MAX_NUM_OPERATIONS as usize
                                    {
                                        trace!(
                                            c"Shuffle Op %d, demanded bytes: %#04x\n".as_ptr(),
                                            Graph::index(Self::input_graph(this), op).id(),
                                            demand.bytes.bytes() as u32
                                        );
                                        ZoneVectorOperation::emplace_back_demanded_bytes(
                                            &raw mut (*this).demanded_bytes,
                                            &raw mut shuffle,
                                            &raw mut demand.bytes,
                                        );
                                    } else if !(*this).demanded_limit_reached {
                                        trace!(c"Demanded elements limit reached in RecordOp\n".as_ptr());
                                        (*this).demanded_limit_reached = true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// For the given op, return whether we have now visited it from all of its
    /// users and so we know all of the used bytes.
    pub unsafe fn add_user_and_check_found_all(
        this: *mut Self,
        op: *const Operation,
        mut demand: DemandState,
    ) -> optional<DemandState> {
        for multi_use in rt::each(
            ZoneVector::<MultiUserBits>::begin(&raw mut (*this).to_revisit),
            ZoneVector::<MultiUserBits>::end(&raw mut (*this).to_revisit),
        ) {
            if (*multi_use).op() == op {
                MultiUserBits::add(multi_use, demand);
                if (*multi_use).found_all_users() {
                    // Ensure we don't visit this again from the top-level search.
                    UnorderedSetOperation::insert(&raw mut (*this).visited.base, &mut { op });
                    if (*V8_FLAGS.p()).trace_wasm_simd_shuffle.to_bool() {
                        print_f(
                            c"Found all users (%d) of Op %d, demanded bytes: %#04x\n".as_ptr(),
                            rt::va!(
                                (*op).saturated_use_count.get_maybe_saturated() as i32,
                                Graph::index(Self::input_graph(this), op).id(),
                                (*multi_use).demand().bytes.bytes() as u32
                            ),
                        );
                    }
                    return optional::from_v((*multi_use).demand());
                }
                return optional::new();
            }
        }
        if ZoneVector::<MultiUserBits>::size(&raw const (*this).to_revisit) < Self::MAX_NUM_OPERATIONS as usize {
            ZoneVector::<MultiUserBits>::emplace_back_demand_state(
                &raw mut (*this).to_revisit,
                &mut { op },
                &raw mut demand,
                &mut 1,
            );
        } else if !(*this).revisit_limit_reached {
            trace!(c"Revisit limit reached\n".as_ptr());
            (*this).revisit_limit_reached = true;
        }
        optional::new()
    }

    pub unsafe fn try_search_through_pass_thru(
        this: *const Self,
        op: *const Operation,
        demand: *mut DemandState,
        bytes_per_lane: u8,
    ) -> bool {
        if (*demand).pass_thru_depth >= Self::MAX_PASS_THRU_DEPTH {
            trace!(
                c"Pass-through depth limit reached at Op %d\n".as_ptr(),
                Graph::index(Self::input_graph(this), op).id()
            );
            return false;
        }
        DemandedBytes::widen_to_lane_boundary(&raw mut (*demand).bytes, bytes_per_lane);
        (*demand).pass_thru_depth = (*demand).pass_thru_depth.wrapping_add(1);
        true
    }

    pub unsafe fn record_partial_op(this: *mut Self, op: *const Operation, demand: DemandState) {
        // Don't record it if we can't reduce it.
        if demand.bytes.is_all() {
            return;
        }
        trace!(
            c"Recording partial Op %d, demanded bytes: %#04x\n".as_ptr(),
            Graph::index(Self::input_graph(this), op).id(),
            demand.bytes.bytes() as u32
        );
        let unop = Operation::try_cast::<Simd128UnaryOp, { OperationT::<Simd128UnaryOp>::OPCODE as u8 }>(op);
        if !unop.is_null() {
            Self::record_partial_op_simd128_unary_op(this, unop, demand);
        } else {
            let binop = Operation::try_cast::<Simd128BinopOp, { OperationT::<Simd128BinopOp>::OPCODE as u8 }>(op);
            if !binop.is_null() {
                Self::record_partial_op_simd128_binop_op(this, binop, demand);
            } else {
                let shiftop = Operation::try_cast::<Simd128ShiftOp, { OperationT::<Simd128ShiftOp>::OPCODE as u8 }>(op);
                if !shiftop.is_null() {
                    Self::record_partial_op_simd128_shift_op(this, shiftop, demand);
                } else {
                    let ternary =
                        Operation::try_cast::<Simd128TernaryOp, { OperationT::<Simd128TernaryOp>::OPCODE as u8 }>(op);
                    if !ternary.is_null() {
                        Self::record_partial_op_simd128_ternary_op(this, ternary, demand);
                    } else {
                        let shuffle = Operation::try_cast::<
                            Simd128ShuffleOp,
                            { OperationT::<Simd128ShuffleOp>::OPCODE as u8 },
                        >(op);
                        if !shuffle.is_null() {
                            trace!(
                                c"Recording partial ShuffleOp %d, demanded lanes: %#04x\n".as_ptr(),
                                Graph::index(Self::input_graph(this), op).id(),
                                demand.bytes.bytes() as u32
                            );
                            if Self::add_user_and_check_found_all(this, &raw const (*shuffle).base.base.base, demand)
                                .to_bool()
                            {
                                if (*V8_FLAGS.p()).trace_wasm_simd_shuffle.to_bool() {
                                    print_f(
                                        c"Found all users (%d) of ShuffleOp %d, demanded lanes: %#04x\n".as_ptr(),
                                        rt::va!(
                                            (*op).saturated_use_count.get_maybe_saturated() as i32,
                                            Graph::index(Self::input_graph(this), op).id(),
                                            demand.bytes.bytes() as u32
                                        ),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pub unsafe fn record_partial_op_simd128_unary_op(
        this: *mut Self,
        unop: *const Simd128UnaryOp,
        mut demand: DemandState,
    ) {
        if Self::is_unary_low_half_op((*unop).kind) || Self::is_unary_pass_thru_op((*unop).kind) {
            // If we've now visited this unop from all of its users, visit its
            // operand.
            let mut merged = Self::add_user_and_check_found_all(this, &raw const (*unop).base.base.base, demand);
            if merged.to_bool() {
                demand = *optional::<DemandState>::deref_mut(&raw mut merged);
                if Self::is_unary_low_half_op((*unop).kind) {
                    DemandedBytes::halve_with_limit(
                        &raw mut demand.bytes,
                        element_size_in_bytes(Simd128UnaryOp::input_element_rep(unop)) as u8,
                    );
                } else if !Self::try_search_through_pass_thru(
                    this,
                    &raw const (*unop).base.base.base,
                    &raw mut demand,
                    element_size_in_bytes(Simd128UnaryOp::input_element_rep(unop)) as u8,
                ) {
                    return;
                }
                Self::add_demand_state(this, Simd128UnaryOp::input(unop).base, demand);
            }
        }
    }

    pub unsafe fn record_partial_op_simd128_binop_op(
        this: *mut Self,
        binop: *const Simd128BinopOp,
        mut demand: DemandState,
    ) {
        if Self::is_binary_low_half_op((*binop).kind) || Self::is_binary_pass_thru_op((*binop).kind) {
            // If we've now visited this binop from all of its users, visit its
            // operands.
            let mut merged = Self::add_user_and_check_found_all(this, &raw const (*binop).base.base.base, demand);
            if merged.to_bool() {
                demand = *optional::<DemandState>::deref_mut(&raw mut merged);
                if Self::is_binary_low_half_op((*binop).kind) {
                    DemandedBytes::halve_with_limit(
                        &raw mut demand.bytes,
                        element_size_in_bytes(Simd128BinopOp::input_element_rep(binop)) as u8,
                    );
                } else if !Self::try_search_through_pass_thru(
                    this,
                    &raw const (*binop).base.base.base,
                    &raw mut demand,
                    element_size_in_bytes(Simd128BinopOp::input_element_rep(binop)) as u8,
                ) {
                    return;
                }
                Self::add_demand_state(this, Simd128BinopOp::left(binop).base, demand);
                Self::add_demand_state(this, Simd128BinopOp::right(binop).base, demand);
            }
        }
    }

    pub unsafe fn record_partial_op_simd128_ternary_op(
        this: *mut Self,
        ternary: *const Simd128TernaryOp,
        mut demand: DemandState,
    ) {
        if Self::is_ternary_pass_thru_op((*ternary).kind) {
            let mut merged = Self::add_user_and_check_found_all(this, &raw const (*ternary).base.base.base, demand);
            if merged.to_bool() {
                demand = *optional::<DemandState>::deref_mut(&raw mut merged);
                if !Self::try_search_through_pass_thru(
                    this,
                    &raw const (*ternary).base.base.base,
                    &raw mut demand,
                    element_size_in_bytes(Simd128TernaryOp::input_element_rep(ternary)) as u8,
                ) {
                    return;
                }
                Self::add_demand_state(this, Simd128TernaryOp::first(ternary).base, demand);
                Self::add_demand_state(this, Simd128TernaryOp::second(ternary).base, demand);
                Self::add_demand_state(this, Simd128TernaryOp::third(ternary).base, demand);
            }
        }
    }

    pub unsafe fn record_partial_op_simd128_shift_op(
        this: *mut Self,
        shiftop: *const Simd128ShiftOp,
        mut demand: DemandState,
    ) {
        if Self::is_shift_pass_thru_op((*shiftop).kind) {
            let mut merged = Self::add_user_and_check_found_all(this, &raw const (*shiftop).base.base.base, demand);
            if merged.to_bool() {
                demand = *optional::<DemandState>::deref_mut(&raw mut merged);
                if !Self::try_search_through_pass_thru(
                    this,
                    &raw const (*shiftop).base.base.base,
                    &raw mut demand,
                    element_size_in_bytes(Simd128ShiftOp::input_element_rep(shiftop)) as u8,
                ) {
                    return;
                }
                if (*V8_FLAGS.p()).trace_wasm_simd_shuffle.to_bool() {
                    print_f(
                        c"Found all users (%d) of ShiftOp %d, demanded lanes: %#04x\n".as_ptr(),
                        rt::va!(
                            (*shiftop).base.base.base.saturated_use_count.get_maybe_saturated() as i32,
                            Graph::index(Self::input_graph(this), &raw const (*shiftop).base.base.base).id(),
                            demand.bytes.bytes() as u32
                        ),
                    );
                }
                Self::add_demand_state(this, Simd128ShiftOp::input(shiftop).base, demand);
            }
        }
    }

    pub unsafe fn revisit_shuffle(this: *mut Self, shuffle: *const Simd128ShuffleOp, mut demanded: DemandedBytes) {
        // The shuffle may have been recorded previously because it had a single user,
        // but that user may have been used by multiple others. Once all those users
        // have been visited, we may now know that fewer bytes are demanded.
        let mut i: u32 = 0;
        while (i as usize) < ZoneVectorOperation::size(&raw const (*this).demanded_bytes) {
            if (*ZoneVectorOperation::index(&raw mut (*this).demanded_bytes, i as usize)).first
                == &raw const (*shuffle).base.base.base
            {
                (*ZoneVectorOperation::index(&raw mut (*this).demanded_bytes, i as usize)).second = demanded;
                return;
            }
            i = i.wrapping_add(1);
        }
        if ZoneVectorOperation::size(&raw const (*this).demanded_bytes) < Self::MAX_NUM_OPERATIONS as usize {
            ZoneVectorOperation::emplace_back_demanded_bytes(
                &raw mut (*this).demanded_bytes,
                &mut { shuffle },
                &raw mut demanded,
            );
        } else if !(*this).demanded_limit_reached {
            trace!(c"Demanded elements limit reached in RevisitShuffle\n".as_ptr());
            (*this).demanded_limit_reached = true;
        }
    }

    pub unsafe fn revisit(this: *mut Self) {
        for multi_user in rt::each(
            ZoneVector::<MultiUserBits>::begin(&raw mut (*this).to_revisit),
            ZoneVector::<MultiUserBits>::end(&raw mut (*this).to_revisit),
        ) {
            if (*multi_user).found_all_users() {
                let op = (*multi_user).op();
                let shuffle =
                    Operation::try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>(op);
                if !shuffle.is_null() {
                    Self::revisit_shuffle(this, shuffle, (*multi_user).demand().bytes);
                }
            }
        }
        ZoneVector::<MultiUserBits>::clear(&raw mut (*this).to_revisit);
        (*this).revisit_limit_reached = false;
    }
}

impl WasmShuffleAnalyzerReduction {
    pub unsafe fn search(this: *mut Self, op: *const Operation) -> ReductionSearchResult {
        let binop = Operation::try_cast::<Simd128BinopOp, { OperationT::<Simd128BinopOp>::OPCODE as u8 }>(op);
        if !binop.is_null() {
            return Self::search_simd128_binop_op(this, binop);
        } else {
            let phi = Operation::try_cast::<PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>(op);
            if !phi.is_null() {
                return Self::search_phi_op(this, phi);
            }
        }
        ReductionSearchResult::Continue
    }
}

pub unsafe fn is_top_bottom_interleave(shuffle_op: *const Simd128ShuffleOp) -> bool {
    if !shuffle_op.is_null() && Simd128ShuffleOp::left(shuffle_op).base.eq(Simd128ShuffleOp::right(shuffle_op).base) {
        rt::local!(shuffle_bytes, array<u8, 16>);
        copy_n::<__wrap_iter<*const u8>, __wrap_iter<*mut u8>>(
            array::<u8, 16>::begin_const(&raw const (*shuffle_op).shuffle),
            SIMD128_SIZE,
            array::<u8, 16>::begin(shuffle_bytes),
        );
        return matches!(SimdShuffle::try_match_canonical(shuffle_bytes), CanonicalShuffle::S16x8TopBottomInterleave);
    }
    false
}

impl WasmShuffleAnalyzerReduction {
    pub unsafe fn search_simd128_binop_op(this: *mut Self, binop: *const Simd128BinopOp) -> ReductionSearchResult {
        // Starting at the input to an I32x4AddReduce, walk backwards through a
        // reduction tree:
        //   * i32x4_add keeps the search inside the tree by visiting both inputs.
        //   * i32x4_dot_i8x16_s is a leaf candidate. We only record it when both inputs
        //     are the canonical generated shuffle used before dot-product lowering.
        //
        // Dots already accepted by an earlier reduction search abort this search.
        //
        // Example:
        //                     -----
        //                     |   |
        //                     v   |
        //                    Phi  |
        //          Sub  Dot /     |
        //           \   /  /      |
        // Mul  Dot   Add  /       ^
        //   \  /      \  /        |
        //   Add       Add         |
        //      \     /            |
        //        Add -------->-----
        //         |
        //     AddReduce
        // TODO(sparker): Is it worth exploring through Sub operations?

        let binop_index = Graph::index(Self::input_graph(this), &raw const (*binop).base.base.base);
        if !UnorderedSetOpIndexOpIndexZoneAllocator::insert_x(&raw mut (*this).visited.base, &raw const binop_index)
            .second
        {
            return ReductionSearchResult::Continue;
        }
        if !matches!((*binop).kind, Simd128BinopOpKind::I32x4Add | Simd128BinopOpKind::I32x4DotI8x16S) {
            return ReductionSearchResult::Continue;
        }
        UnorderedSetOpIndexOpIndexZoneAllocator::insert_x(&raw mut (*this).nodes.base, &raw const binop_index);
        let left = Graph::get(Self::input_graph(this), Simd128BinopOp::left(binop).base);
        let right = Graph::get(Self::input_graph(this), Simd128BinopOp::right(binop).base);
        if matches!((*binop).kind, Simd128BinopOpKind::I32x4Add) {
            if matches!(Self::search(this, left), ReductionSearchResult::Abort) {
                return ReductionSearchResult::Abort;
            }
            if matches!(Self::search(this, right), ReductionSearchResult::Abort) {
                return ReductionSearchResult::Abort;
            }
        } else if matches!((*binop).kind, Simd128BinopOpKind::I32x4DotI8x16S) {
            if UnorderedSetOpIndexOpIndexZoneAllocator::contains(
                (*this).existing_dot_candidates as *const UnorderedSetOpIndexOpIndexZoneAllocator,
                &raw const binop_index,
            ) {
                trace!(c"Aborting reduction search at already discovered dot %d\n".as_ptr(), binop_index.id());
                <SmallVector<DotCandidate, 2>>::clear(&raw mut (*this).dot_candidates);
                return ReductionSearchResult::Abort;
            }
            let shuffle_left =
                Operation::try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>(left);
            let shuffle_right =
                Operation::try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>(right);
            if is_top_bottom_interleave(shuffle_left) && is_top_bottom_interleave(shuffle_right) {
                // When we generate I32x4DotI8x16S, we use shuffles to reorder the
                // inputs to preserve the semantics. But now that we've discovered that
                // the result is being horizontally reduced, we know the order of the
                // summation is not important. So, we can remove those shuffles.
                trace!(
                    c"Found a Dot candidate: %d\n".as_ptr(),
                    Graph::index(Self::input_graph(this), &raw const (*binop).base.base.base).id()
                );
                <SmallVector<DotCandidate, 2>>::emplace_back_2::<
                    OpIndex,
                    V<WordWithBits<128>>,
                    V<WordWithBits<128>>,
                    OpIndex,
                    V<WordWithBits<128>>,
                >(
                    &raw mut (*this).dot_candidates,
                    &mut Graph::index(Self::input_graph(this), &raw const (*binop).base.base.base),
                    &mut Simd128ShuffleOp::left(shuffle_left),
                    &mut Simd128ShuffleOp::left(shuffle_right),
                );
            }
        }
        ReductionSearchResult::Continue
    }

    pub unsafe fn search_phi_op(this: *mut Self, phi: *const PhiOp) -> ReductionSearchResult {
        // We search through phis so we can support an in-loop reduction, and the
        // search supports unrolled loops too.
        let phi_index = Graph::index(Self::input_graph(this), &raw const (*phi).base.base);
        if !UnorderedSetOpIndexOpIndexZoneAllocator::insert_x(&raw mut (*this).visited.base, &raw const phi_index)
            .second
        {
            return ReductionSearchResult::Continue;
        }
        UnorderedSetOpIndexOpIndexZoneAllocator::insert_x(&raw mut (*this).nodes.base, &raw const phi_index);
        trace!(c"Found new phi %d\n".as_ptr(), phi_index.id());
        let range = OperationT::<PhiOp>::inputs_const(phi as *const OperationT<PhiOp>);
        for input in rt::values(range.begin(), range.end()) {
            if matches!(Self::search(this, Graph::get(Self::input_graph(this), input)), ReductionSearchResult::Abort) {
                return ReductionSearchResult::Abort;
            }
        }
        ReductionSearchResult::Continue
    }

    /// Iterate through all the discovered nodes and look at their users, which we
    /// should have discovered them all. The other manual checks are for reduce node
    /// users.
    pub unsafe fn uses_stay_in_reduction(this: *const Self, use_map: *const Simd128UseMap) -> bool {
        let mut begin = UnorderedSetOpIndexOpIndexZoneAllocator::begin_const(&raw const (*this).nodes.base);
        let end = UnorderedSetOpIndexOpIndexZoneAllocator::end_const(&raw const (*this).nodes.base);
        while ne_hash_const_iterator::<OpIndex, OpIndex>(begin, end) {
            let node = *begin.deref();
            let range = UseMap::uses(use_map as *const UseMap, node);
            for use_ in rt::values(range.begin(), range.end()) {
                if UnorderedSetOpIndexOpIndexZoneAllocator::contains(&raw const (*this).nodes.base, &raw const use_) {
                    continue;
                }
                let use_op = Graph::get(Self::input_graph(this), use_);
                if (*use_op).saturated_use_count.is(0) && !Operation::is_required_when_unused(use_op) {
                    continue;
                }
                // We allow any other I32x4AddReduce operation that we didn't discover as
                // part of the search.
                let reduce =
                    Operation::try_cast::<Simd128ReduceOp, { OperationT::<Simd128ReduceOp>::OPCODE as u8 }>(use_op);
                if !reduce.is_null() {
                    if matches!((*reduce).kind, Simd128ReduceOpKind::I32x4AddReduce) {
                        continue;
                    }
                }
                trace!(c"Reduction node %d has outside user %d\n".as_ptr(), node.id(), use_.id());
                return false;
            }
            HashConstIteratorOpIndexHashNodePtr::inc(&raw mut begin);
        }
        true
    }
}

impl WasmShuffleAnalyzer {
    pub unsafe fn run(this: *mut Self) {
        trace!(c"Running WasmShuffleAnalyzer\n".as_ptr());
        let mut processed = Graph::block_count(Self::input_graph(this));
        while processed > 0 {
            let block_index = BlockIndex::with_id(processed - 1);
            trace!(c"BLOCK %d\n".as_ptr(), block_index.id());
            let block = Graph::get_block_index_const(Self::input_graph(this), block_index);
            let mut idx_range = Graph::operation_indices(Self::input_graph(this), block);
            let range = reversed_ref::<iterator_range<OpIndexIterator>, OpIndexIterator>(&raw mut idx_range);
            let mut begin = iterator_range::<reverse_iterator<OpIndexIterator>>::begin_2(&raw const range);
            let end = iterator_range::<reverse_iterator<OpIndexIterator>>::end_2(&raw const range);
            while ne_op_index_iterator(begin, end) {
                let op_idx = begin.deref_op_index_iterator();
                let op = Graph::get(Self::input_graph(this), op_idx);
                Self::process(this, op);
                reverse_iterator::<OpIndexIterator>::inc(&raw mut begin);
            }
            DemandedByteAnalysis::revisit(&raw mut (*this).demanded_byte_analysis);
            // TODO(sparker): Reset the state after each block? Currently our testing
            // requires being able to look at demanded_bytes.
            processed -= 1;
        }
    }

    pub unsafe fn process(this: *mut Self, op: *const Operation) {
        if should_skip_operation(op) {
            return;
        }
        let unop = Operation::try_cast::<Simd128UnaryOp, { OperationT::<Simd128UnaryOp>::OPCODE as u8 }>(op);
        if !unop.is_null() {
            Self::process_unary(this, unop);
            return;
        }
        let binop = Operation::try_cast::<Simd128BinopOp, { OperationT::<Simd128BinopOp>::OPCODE as u8 }>(op);
        if !binop.is_null() {
            Self::process_binary(this, binop);
            return;
        }
        let shuffle_op = Operation::try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>(op);
        if !shuffle_op.is_null() {
            Self::process_shuffle(this, shuffle_op);
            return;
        }
        let replace_op =
            Operation::try_cast::<Simd128ReplaceLaneOp, { OperationT::<Simd128ReplaceLaneOp>::OPCODE as u8 }>(op);
        if !replace_op.is_null() {
            Self::process_replace_lane(this, replace_op);
            return;
        }
        let extract_op =
            Operation::try_cast::<Simd128ExtractLaneOp, { OperationT::<Simd128ExtractLaneOp>::OPCODE as u8 }>(op);
        if !extract_op.is_null() {
            Self::process_extract_lane(this, extract_op);
            return;
        }
        let lane_op =
            Operation::try_cast::<Simd128LaneMemoryOp, { OperationT::<Simd128LaneMemoryOp>::OPCODE as u8 }>(op);
        if !lane_op.is_null() {
            Self::process_lane_memory(this, lane_op);
            return;
        }
        let reduce_op = Operation::try_cast::<Simd128ReduceOp, { OperationT::<Simd128ReduceOp>::OPCODE as u8 }>(op);
        if !reduce_op.is_null() {
            Self::process_reduce(this, reduce_op);
        }
    }

    pub unsafe fn process_unary(this: *mut Self, unop: *const Simd128UnaryOp) {
        DemandedByteAnalysis::add_op(&raw mut (*this).demanded_byte_analysis, unop, DemandedBytes::all());
    }

    pub unsafe fn process_binary(this: *mut Self, binop: *const Simd128BinopOp) {
        DemandedByteAnalysis::add_op_simd128_binop_op(
            &raw mut (*this).demanded_byte_analysis,
            binop,
            DemandedBytes::all(),
        );
        Self::process_narrow_shuffle(this, binop);
    }

    pub unsafe fn process_replace_lane(this: *mut Self, replace_op: *const Simd128ReplaceLaneOp) {
        // FP16 isn't supported.
        if matches!((*replace_op).kind, Simd128ReplaceLaneOpKind::F16x8) {
            return;
        }
        let load = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(Graph::get(
            Self::input_graph(this),
            Simd128ReplaceLaneOp::new_lane(replace_op).base,
        ));
        if !load.is_null() {
            let replace_bytes = element_size_in_bytes(Simd128ReplaceLaneOp::element_rep((*replace_op).kind));
            if (*load).base.base.saturated_use_count.is(1)
                && (*load).loaded_rep.size_in_bytes() as i32 == replace_bytes
                && !(*load).kind.tagged_base_bit()
                && !(*load).kind.is_atomic()
            {
                Self::add_load_lane_candidate(this, load, replace_op);
            }
        }
    }

    pub unsafe fn process_extract_lane(this: *mut Self, extract_op: *const Simd128ExtractLaneOp) {
        DemandedByteAnalysis::add_op_simd128_extract_lane_op(
            &raw mut (*this).demanded_byte_analysis,
            extract_op,
            DemandedBytes::all(),
        );
    }

    pub unsafe fn process_lane_memory(this: *mut Self, lane_op: *const Simd128LaneMemoryOp) {
        DemandedByteAnalysis::add_op_simd128_lane_memory_op(
            &raw mut (*this).demanded_byte_analysis,
            lane_op,
            DemandedBytes::all(),
        );
    }

    pub unsafe fn process_reduce(this: *mut Self, reduce_op: *const Simd128ReduceOp) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShuffleWindows {
    pub shuffle_out_window: ShuffleWindow,
    pub shuffle_in_window: ShuffleWindow,
}

/// Searches for a contiguous window of size `shuffle_in_demanded` within
/// `shuffle` such that all elements in the window are sourced from `side`, and
/// all elements outside of the window are sourced from the other side. Returns
/// both the matching output window and the corresponding input window if one
/// exists. Examples accepted for the left side are: [ 9 ] [ 8, 9 ]
/// [ 2, 3, 4, 5 ] [ 5, 4, 3, 2 ] [ 3, 2, 5, 4 ] [ 3, 3, 3, 3 ]
/// [ 0, 2, 4, 6, 8, 10, 12, 14 ]. In these cases, we also have to ensure
/// that there's not another instance of a value 0-15 in the shuffle.
pub unsafe fn get_windows(
    shuffle_in: *const Simd128ShuffleOp,
    shuffle_out: *const Simd128ShuffleOp,
    shuffle: span<u8, *const u8>,
    side: ShuffleSide,
    shuffle_in_demanded: DemandedBytes,
) -> optional<ShuffleWindows> {
    let window_size = shuffle_in_demanded.bytes() as usize;
    if window_size > shuffle.size() {
        return optional::new();
    }
    let in_range = GetWindowsClosure { side };
    // Sliding window over the demanded shuffle output bytes. Stop once a full
    // window would exceed bounds.
    let mut i: usize = 0;
    while i.wrapping_add(window_size) <= shuffle.size() {
        'next: {
            let before = shuffle.first(i);
            let window = shuffle.subspan(i, window_size);
            let after = shuffle.subspan(i.wrapping_add(window_size), DYNAMIC_EXTENT);
            // Test for a valid range in the window, with no other instances of
            // in_range.
            if all_of_wrap_iter::<u8, GetWindowsClosure>(window.begin(), window.end(), in_range)
                && none_of_wrap_iter::<*const u8, GetWindowsClosure>(after.begin(), after.end(), in_range)
                && none_of_wrap_iter::<*const u8, GetWindowsClosure>(before.begin(), before.end(), in_range)
            {
                let shuffle_out_window = ShuffleWindow::new(shuffle_out, i as u8, shuffle_in_demanded);
                let input_demanded = shuffle_out_window.input_demanded();
                let input_begin = (shuffle_out_window.lowest_input_byte() as i32 % SIMD128_SIZE) as u8;
                // input_demanded will round up to the nearest power of two, so ensure that
                // the range is still in-bounds.
                if input_begin as i32 + input_demanded.bytes() as i32 > SIMD128_SIZE {
                    break 'next;
                }
                let shuffle_in_window = ShuffleWindow::new(shuffle_in, input_begin, input_demanded);
                return optional::from_v_5(&mut ShuffleWindows { shuffle_out_window, shuffle_in_window });
            }
        }
        i = i.wrapping_add(1);
    }
    optional::new()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetWindowsClosure {
    pub side: ShuffleSide,
}

impl GetWindowsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u8) -> bool { in_range(i, (*this).side) }
}

impl minimize_command::Call<u8, bool, 0, (), 0> for GetWindowsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: u8) -> bool { GetWindowsClosure::call(this, i) }
}

impl WasmShuffleAnalyzer {
    /// Return true if shuffle_op will be reduced.
    pub unsafe fn process_shuffle_of_shuffle(
        this: *mut Self,
        shuffle_in: *const Simd128ShuffleOp,
        shuffle_out: *const Simd128ShuffleOp,
        side: ShuffleSide,
    ) -> bool {
        // Suppose we have two 16-byte shuffles:
        // |---a1---|---b3---|--------|--------|  shuffle_in = (a, b)
        //
        // |---a1---|---b3---|---c?---|---c?---|  shuffle_out = (shuffle_in, c)
        //
        // As only half of the shuffle_in is used, it means that half the work of
        // shuffle_in is wasted so, here, we try to reduce shuffle_in to a more narrow
        // kind. In the case above we can simply truncate shuffle_in.shuffle but
        // there are other situations which involve more work:
        //
        // In the following case, shuffle_in.shuffle needs to be shifted left so that
        // it writes the required bytes to the low half of the result. This then means
        // that shuffle_out.shuffle needs to be updated to read from the low half.
        //
        // |--------|--------|---a1---|---b3---|  shuffle_in = (a, b)
        //
        // |---a1---|---b3---|---c?---|---c?---|  shuffle_out = (shuffle_in, c)
        //
        // And we're not restricted to half vectors. If `get_windows` returns a
        // value, it marks both the exclusive window, in shuffle_out, that is defined
        // by shuffle_in and the corresponding input window in shuffle_in. So, for the
        // below shuffle we'd find that shuffle_out.left() could be reduced to
        // DemandedBytes::low(8) because there's a single 8-byte window, in
        // shuffle_out, that reads from its left input.
        //
        // shuffle_out = [ 19, 18, 17, 16, 2, 3, 2, 3, 2, 3, 2, 3, 20, 21, 22, 23 ]
        //                                 ^
        //                                 |
        //      get_windows().shuffle_out_window.begin_index() = 4
        //
        // Once we create a ShuffleWindow, from shuffle_out, it can be deduced that
        // only two bytes of shuffle_in are used. So:
        // shuffle_out_window.begin_index() == 4.
        // shuffle_out_window.lowest_input_byte() == 2
        // shuffle_out_window.input_demanded() == 2.
        //
        // shuffle_in_window.begin_index() == 2
        // shuffle_in_window.demanded_bytes() == 2
        //
        // shuffle_in will be added to the shuffle_to_shift list, with
        // DemandedBytes::low(2), and its begin_index set to 2. When this shuffle
        // is reduced, it will now write bytes 2 and 3 into bytes 0 and 1.
        // shuffle_out will be added to the shuffles_to_read_shifted list which will
        // update its shuffle array to look at indices 0 and 1, instead of 2 and 3.

        // If shuffle_out is already scheduled to be shifted to expose a specific
        // window at index 0, its unshifted elements cannot be used as shuffle_out
        // without conflicting coordinate transformations.
        if Self::is_shuffle_to_shift(this, shuffle_out) {
            return false;
        }
        let shuffle_out_demanded = Self::get_demanded_bytes(this, &raw const (*shuffle_out).base.base.base);
        let shuffle_out_bytes = span::<u8, *const u8>::with_first(
            array::<u8, 16>::data_const(&raw const (*shuffle_out).shuffle),
            shuffle_out_demanded.bytes() as usize,
        );
        {
            let mut t = rt::room!([i32; 4]);
            *(&raw mut t as *mut i32) = 8;
            *(&raw mut t as *mut i32).add(1) = 4;
            *(&raw mut t as *mut i32).add(2) = 2;
            *(&raw mut t as *mut i32).add(3) = 1;
            let range = initializer_list::<i32> { __begin: &raw mut t as *const i32, __size: 4 };
            for at_1 in rt::each(range.begin(), range.end()) {
                let bytes = *at_1 as u8;
                let shuffle_in_demanded = DemandedBytes::low_with_num_bytes(bytes);
                let mut maybe_windows =
                    get_windows(shuffle_in, shuffle_out, shuffle_out_bytes, side, shuffle_in_demanded);
                if optional::<ShuffleWindows>::to_bool_2(&raw const maybe_windows) {
                    let mut shuffle_out_window =
                        (*optional::<ShuffleWindows>::arrow_mut(&raw mut maybe_windows)).shuffle_out_window;
                    let mut shuffle_in_window =
                        (*optional::<ShuffleWindows>::arrow_mut(&raw mut maybe_windows)).shuffle_in_window;
                    trace!(
                        c"Found a window of size %d starting at index %d.\n".as_ptr(),
                        shuffle_out_window.output_demanded().bytes() as i32,
                        shuffle_out_window.begin_index() as i32
                    );
                    if (*V8_FLAGS.p()).trace_wasm_simd_shuffle.to_bool() {
                        if (*V8_FLAGS.p()).trace_wasm_simd_shuffle.to_bool() {
                            print_f(
                                c"%d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d\n".as_ptr(),
                                rt::va!(
                                    *array::<u8, 16>::index_const(&raw const (*shuffle_out).shuffle, 0) as i32,
                                    *array::<u8, 16>::index_const(&raw const (*shuffle_out).shuffle, 1) as i32,
                                    *array::<u8, 16>::index_const(&raw const (*shuffle_out).shuffle, 2) as i32,
                                    *array::<u8, 16>::index_const(&raw const (*shuffle_out).shuffle, 3) as i32,
                                    *array::<u8, 16>::index_const(&raw const (*shuffle_out).shuffle, 4) as i32,
                                    *array::<u8, 16>::index_const(&raw const (*shuffle_out).shuffle, 5) as i32,
                                    *array::<u8, 16>::index_const(&raw const (*shuffle_out).shuffle, 6) as i32,
                                    *array::<u8, 16>::index_const(&raw const (*shuffle_out).shuffle, 7) as i32,
                                    *array::<u8, 16>::index_const(&raw const (*shuffle_out).shuffle, 8) as i32,
                                    *array::<u8, 16>::index_const(&raw const (*shuffle_out).shuffle, 9) as i32,
                                    *array::<u8, 16>::index_const(&raw const (*shuffle_out).shuffle, 10) as i32,
                                    *array::<u8, 16>::index_const(&raw const (*shuffle_out).shuffle, 11) as i32,
                                    *array::<u8, 16>::index_const(&raw const (*shuffle_out).shuffle, 12) as i32,
                                    *array::<u8, 16>::index_const(&raw const (*shuffle_out).shuffle, 13) as i32,
                                    *array::<u8, 16>::index_const(&raw const (*shuffle_out).shuffle, 14) as i32,
                                    *array::<u8, 16>::index_const(&raw const (*shuffle_out).shuffle, 15) as i32
                                ),
                            );
                        }
                    }
                    // The incoming shuffle can be reduced because, at least a part of, it
                    // defines a consecutive part of shuffle_out.

                    if shuffle_in_window.output_demanded().is_all() {
                        continue;
                    }
                    // Use shuffle_out_window to obtain the begin index of shuffle_in. And we
                    // look at the indices used by shuffle_out to recalculate DemandedBytes
                    // for shuffle_in too.
                    trace!(
                        c"Incoming ShuffleOp can be reduced to %d bytes, from byte %d\n".as_ptr(),
                        shuffle_in_window.output_demanded().bytes() as i32,
                        shuffle_in_window.begin_index() as i32
                    );
                    if shuffle_out_window.input_requires_shift() {
                        // shuffle_in needs to write the selected shuffle_in_demanded_bytes of
                        // bytes into its LSBs.
                        SmallVectorZoneAllocator::<ShuffleWindow, 8>::emplace_back(
                            &raw mut (*this).shuffles_to_shift.base,
                            &raw mut shuffle_in_window,
                        );
                        // shuffle_out.shuffle will need to be updated to read the modified
                        // shuffle_in.
                        SmallVectorZoneAllocator::<ShuffleWindow, 8>::emplace_back(
                            &raw mut (*this).shuffles_to_read_shifted.base,
                            &raw mut shuffle_out_window,
                        );
                    }
                    // shuffle_in will be reduced.
                    DemandedByteAnalysis::record_op(
                        &raw mut (*this).demanded_byte_analysis,
                        &raw const (*shuffle_in).base.base.base,
                        shuffle_in_window.output_demanded(),
                    );
                    return true;
                }
            }
        }
        false
    }

    pub unsafe fn could_load_pair(this: *const Self, load0: *const LoadOp, load1: *const LoadOp) -> bool {
        // Before adding a candidate, ensure that the loads can be scheduled together
        // and that the accesses are consecutive.
        if !(*load0).kind.eq((*load1).kind) {
            return false;
        }
        // Only try this for loads in the same block.
        if Graph::block_index_of_operation(Self::input_graph(this), &raw const (*load0).base.base)
            .ne(Graph::block_index_of_operation(Self::input_graph(this), &raw const (*load1).base.base))
        {
            return false;
        }
        if LoadOp::base(load0).ne(LoadOp::base(load1)) {
            return false;
        }
        if ne(LoadOp::index(load0), LoadOp::index(load1)) {
            return false;
        }
        // TODO(sparker): Can we use absolute diff..? I guess this would require
        // some permutation after the load.
        if (*load1).offset.wrapping_sub((*load0).offset) != SIMD128_SIZE {
            return false;
        }
        // Calculate whether second can be moved next to first by comparing the
        // effects through the sequence of operations in between.
        let can_reschedule = CouldLoadPairClosure { this_: this };
        let mut first_idx = Graph::index(Self::input_graph(this), &raw const (*load0).base.base);
        let mut second_idx = Graph::index(Self::input_graph(this), &raw const (*load1).base.base);
        if first_idx.offset() > second_idx.offset() {
            swap_ref::<OpIndex>(&raw mut first_idx, &raw mut second_idx);
        }
        CouldLoadPairClosure::call(&raw const can_reschedule, first_idx, second_idx)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CouldLoadPairClosure {
    pub this_: *const WasmShuffleAnalyzer,
}

impl CouldLoadPairClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, first_idx: OpIndex, second_idx: OpIndex) -> bool {
        let second = Graph::get(WasmShuffleAnalyzer::input_graph((*this).this_), second_idx);
        let second_effects = Operation::effects(second);
        let mut prev_idx = Graph::previous_index(WasmShuffleAnalyzer::input_graph((*this).this_), second_idx);
        let second_is_trapping_load = Operation::is_trapping_load(second);
        while prev_idx.ne(first_idx) {
            let prev_op = Graph::get(WasmShuffleAnalyzer::input_graph((*this).this_), prev_idx);
            let prev_effects = Operation::effects(prev_op);
            let both_protected = second_is_trapping_load && Operation::is_trapping_load(prev_op);
            if both_protected && cannot_swap_trapping_loads(prev_effects, second_effects) {
                return false;
            } else if cannot_swap_operations(prev_effects, second_effects) {
                return false;
            }
            prev_idx = Graph::previous_index(WasmShuffleAnalyzer::input_graph((*this).this_), prev_idx);
        }
        true
    }
}

impl WasmShuffleAnalyzer {
    pub unsafe fn add_load_multiple_candidate(
        this: *mut Self,
        even_shuffle: *const Simd128ShuffleOp,
        odd_shuffle: *const Simd128ShuffleOp,
        left: *const LoadOp,
        right: *const LoadOp,
        mut kind: Simd128LoadPairDeinterleaveOpKind,
    ) {
        if Self::could_load_pair(this, left, right) {
            <SmallVector<DeinterleaveLoadCandidate, 8>>::emplace_back_load_op(
                &raw mut (*this).deinterleave_load_candidates,
                &raw mut kind,
                left,
                right,
                even_shuffle,
                odd_shuffle,
            );
        }
    }

    pub unsafe fn process_shuffle_of_loads(
        this: *mut Self,
        shuffle: *const Simd128ShuffleOp,
        left: *const LoadOp,
        right: *const LoadOp,
    ) {
        // We're looking for two shuffle users of these two loads, so ensure the
        // number of users doesn't exceed two.
        if !(*left).base.base.saturated_use_count.is(2) || !(*right).base.base.saturated_use_count.is(2) {
            return;
        }
        // Look for even and odd shuffles. If we find one, then also check if we've
        // already found another shuffle, performing the opposite action, on the same
        // two loads. And if this is true, then we add a candidate including both
        // shuffles and both loads.
        let add_shuffle = ProcessShuffleOfLoadsClosure { this_: this, shuffle, left, right };
        if Self::get_demanded_bytes(this, &raw const (*shuffle).base.base.base).is_all() {
            // Full width shuffles.
            rt::local!(shuffle_bytes, array<u8, 16>);
            copy_n::<__wrap_iter<*const u8>, __wrap_iter<*mut u8>>(
                array::<u8, 16>::begin_const(&raw const (*shuffle).shuffle),
                SIMD128_SIZE,
                array::<u8, 16>::begin(shuffle_bytes),
            );
            let canonical = SimdShuffle::try_match_canonical(shuffle_bytes);
            match canonical {
                CanonicalShuffle::S64x2Even => {
                    ProcessShuffleOfLoadsClosure::call(
                        &raw const add_shuffle,
                        &raw mut (*this).even_64x2_shuffles,
                        &raw const (*this).odd_64x2_shuffles,
                        true,
                        Simd128LoadPairDeinterleaveOpKind::_64x4,
                    );
                }
                CanonicalShuffle::S64x2Odd => {
                    ProcessShuffleOfLoadsClosure::call(
                        &raw const add_shuffle,
                        &raw mut (*this).odd_64x2_shuffles,
                        &raw const (*this).even_64x2_shuffles,
                        false,
                        Simd128LoadPairDeinterleaveOpKind::_64x4,
                    );
                }
                CanonicalShuffle::S32x4Even => {
                    ProcessShuffleOfLoadsClosure::call(
                        &raw const add_shuffle,
                        &raw mut (*this).even_32x4_shuffles,
                        &raw const (*this).odd_32x4_shuffles,
                        true,
                        Simd128LoadPairDeinterleaveOpKind::_32x8,
                    );
                }
                CanonicalShuffle::S32x4Odd => {
                    ProcessShuffleOfLoadsClosure::call(
                        &raw const add_shuffle,
                        &raw mut (*this).odd_32x4_shuffles,
                        &raw const (*this).even_32x4_shuffles,
                        false,
                        Simd128LoadPairDeinterleaveOpKind::_32x8,
                    );
                }
                CanonicalShuffle::S16x8Even => {
                    ProcessShuffleOfLoadsClosure::call(
                        &raw const add_shuffle,
                        &raw mut (*this).even_16x8_shuffles,
                        &raw const (*this).odd_16x8_shuffles,
                        true,
                        Simd128LoadPairDeinterleaveOpKind::_16x16,
                    );
                }
                CanonicalShuffle::S16x8Odd => {
                    ProcessShuffleOfLoadsClosure::call(
                        &raw const add_shuffle,
                        &raw mut (*this).odd_16x8_shuffles,
                        &raw const (*this).even_16x8_shuffles,
                        false,
                        Simd128LoadPairDeinterleaveOpKind::_16x16,
                    );
                }
                CanonicalShuffle::S8x16Even => {
                    ProcessShuffleOfLoadsClosure::call(
                        &raw const add_shuffle,
                        &raw mut (*this).even_8x16_shuffles,
                        &raw const (*this).odd_8x16_shuffles,
                        true,
                        Simd128LoadPairDeinterleaveOpKind::_8x32,
                    );
                }
                CanonicalShuffle::S8x16Odd => {
                    ProcessShuffleOfLoadsClosure::call(
                        &raw const add_shuffle,
                        &raw mut (*this).odd_8x16_shuffles,
                        &raw const (*this).even_8x16_shuffles,
                        false,
                        Simd128LoadPairDeinterleaveOpKind::_8x32,
                    );
                }
                _ => {}
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessShuffleOfLoadsClosure {
    pub this_: *mut WasmShuffleAnalyzer,
    pub shuffle: *const Simd128ShuffleOp,
    pub left: *const LoadOp,
    pub right: *const LoadOp,
}

impl ProcessShuffleOfLoadsClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        shuffles: *mut SmallZoneVector<*const Simd128ShuffleOp, 8>,
        other_shuffles: *const SmallZoneVector<*const Simd128ShuffleOp, 8>,
        is_even: bool,
        kind: Simd128LoadPairDeinterleaveOpKind,
    ) {
        SmallVectorZoneAllocator::<*const Simd128ShuffleOp, 8>::push_back(
            shuffles as *mut SmallVectorZoneAllocator<*const Simd128ShuffleOp, 8>,
            (*this).shuffle,
        );
        let mut other_shuffle =
            WasmShuffleAnalyzer::get_other_shuffle_user((*this).this_, (*this).left, (*this).right, other_shuffles);
        if other_shuffle.to_bool() {
            if is_even {
                WasmShuffleAnalyzer::add_load_multiple_candidate(
                    (*this).this_,
                    (*this).shuffle,
                    *optional::<*const Simd128ShuffleOp>::value_mut(&raw mut other_shuffle),
                    (*this).left,
                    (*this).right,
                    kind,
                );
            } else {
                WasmShuffleAnalyzer::add_load_multiple_candidate(
                    (*this).this_,
                    *optional::<*const Simd128ShuffleOp>::value_mut(&raw mut other_shuffle),
                    (*this).shuffle,
                    (*this).left,
                    (*this).right,
                    kind,
                );
            }
        }
    }
}

impl WasmShuffleAnalyzer {
    /// If 'input' is only used by 'shuffle' we may be able to reduce input
    /// based upon the most-significant byte used by shuffle.
    pub unsafe fn try_reduce_from_msb(
        this: *mut Self,
        input: OpIndex,
        shuffle: *const Simd128ShuffleOp,
        side: ShuffleSide,
    ) {
        let shift_window = Self::find_shift_window(this, shuffle);
        let start_index = if !shift_window.is_null() { (*shift_window).begin_index() as i32 } else { 0i32 } as u8;
        let count: u8 = if !shift_window.is_null() {
            (*shift_window).output_demanded().bytes()
        } else {
            Self::get_demanded_bytes(this, &raw const (*shuffle).base.base.base).bytes()
        };
        let mut max = optional::<u8>::new_2();
        for i in 0..count as u32 {
            let index = *array::<u8, 16>::index_const(&raw const (*shuffle).shuffle, (start_index as u32 + i) as usize);
            if in_range(index, side) {
                max = optional::<u8>::from_v_2(
                    ((index as i32 % SIMD128_SIZE) as u8).max(optional::<u8>::value_or(&raw const max, &mut 0)),
                );
            }
        }
        if max.to_bool() {
            // input can be reduced.
            trace!(
                c"Can reduce Op %d based upon max used index: %d\n".as_ptr(),
                input.id(),
                *optional::<u8>::value_mut(&raw mut max) as i32
            );
            DemandedByteAnalysis::add(
                &raw mut (*this).demanded_byte_analysis,
                input,
                DemandedBytes::low_from_max_shuffle_index(*optional::<u8>::value_mut(&raw mut max)),
            );
        }
    }

    pub unsafe fn process_shuffle(this: *mut Self, shuffle: *const Simd128ShuffleOp) {
        let mut reduced_left = false;
        let mut reduced_right = false;
        let left = Graph::get(Self::input_graph(this), Simd128ShuffleOp::left(shuffle).base);
        let right = Graph::get(Self::input_graph(this), Simd128ShuffleOp::right(shuffle).base);
        if !matches!((*shuffle).kind, Simd128ShuffleOpKind::I8x16) {
            return;
        }
        // Experimental flags controls the generation of deinterleaving loads.
        if FlagValues::WASM_DEINTERLEAVE_LOADS.to_bool() {
            let load_left = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(left);
            let load_right = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(right);
            // TODO(sparker): Handle I8x8 shuffles, which will likely mean that the
            // input to the shuffles are Simd128LoadTransformOp::Load64Zero.
            if !load_left.is_null() && !load_right.is_null() {
                Self::process_shuffle_of_loads(this, shuffle, load_left, load_right);
                return;
            }
        }
        // Experimental flags controls reducing shuffles depending on specific bit
        // patterns.
        if FlagValues::FUTURE_WASM_SIMD_OPT.to_bool() {
            let shuffle_left =
                Operation::try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>(left);
            let shuffle_right =
                Operation::try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>(right);
            if !shuffle_left.is_null()
                && matches!((*shuffle_left).kind, Simd128ShuffleOpKind::I8x16)
                && (*shuffle_left).base.base.base.saturated_use_count.is(1)
            {
                reduced_left = Self::process_shuffle_of_shuffle(this, shuffle_left, shuffle, ShuffleSide::Left);
            }
            if !shuffle_right.is_null()
                && matches!((*shuffle_right).kind, Simd128ShuffleOpKind::I8x16)
                && (*shuffle_right).base.base.base.saturated_use_count.is(1)
            {
                reduced_right = Self::process_shuffle_of_shuffle(this, shuffle_right, shuffle, ShuffleSide::Right);
            }
        }
        let max_uses =
            if Simd128ShuffleOp::left(shuffle).base.eq(Simd128ShuffleOp::right(shuffle).base) { 2i32 } else { 1i32 }
                as u8;
        if !reduced_left && (*left).saturated_use_count.is(max_uses as i32) {
            Self::try_reduce_from_msb(this, Simd128ShuffleOp::left(shuffle).base, shuffle, ShuffleSide::Left);
        }
        if !reduced_right && (*right).saturated_use_count.is(max_uses as i32) {
            Self::try_reduce_from_msb(this, Simd128ShuffleOp::right(shuffle).base, shuffle, ShuffleSide::Right);
        }
    }
}

pub unsafe fn get_narrow_shuffle_mask<const NARROWED_LANE_BYTES: i32>(
    lower_lanes: *const array<u8, 8>,
    upper_lanes: *const array<u8, 8>,
) -> array<u8, 16>
where
    GetNarrowShuffleMaskClosure<NARROWED_LANE_BYTES>: Call,
{
    let mut replacement_mask = array::<u8, 16> { __elems: [0; 16] };
    let write_mask_half =
        GetNarrowShuffleMaskClosure::<NARROWED_LANE_BYTES> { replacement_mask: &raw mut replacement_mask };
    <GetNarrowShuffleMaskClosure<NARROWED_LANE_BYTES> as Call>::call(&raw const write_mask_half, lower_lanes, 0);
    <GetNarrowShuffleMaskClosure<NARROWED_LANE_BYTES> as Call>::call(
        &raw const write_mask_half,
        upper_lanes,
        SIMD128_HALF_SIZE,
    );
    replacement_mask
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNarrowShuffleMaskClosure<const NARROWED_LANE_BYTES: i32> {
    pub replacement_mask: *mut array<u8, 16>,
}

impl GetNarrowShuffleMaskClosure<1> {
    #[inline]
    pub unsafe fn call(this: *const Self, lanes: *const array<u8, 8>, output_byte_offset: i32) {
        // Number of lanes after both inputs' lowest eight bytes were widened.
        let lanes_per_input = SIMD128_HALF_SIZE / 1;
        for output_lane in 0..lanes_per_input {
            let source_lane = *array::<u8, 8>::index_const(lanes, output_lane as usize);
            // Second widened vector's indices start after the first's indices.
            let source_offset = if (source_lane as i32) < lanes_per_input {
                source_lane as i32
            } else {
                SIMD128_SIZE + (source_lane as i32 - lanes_per_input)
            } as u8;
            let replacement_byte_offset = output_byte_offset.wrapping_add(output_lane);
            // Select each byte of the original lane.
            for byte in 0..1i32 {
                *array::<u8, 16>::index((*this).replacement_mask, (replacement_byte_offset + byte) as usize) =
                    source_offset.wrapping_add(byte as u8);
            }
        }
    }
}

impl GetNarrowShuffleMaskClosure<2> {
    #[inline]
    pub unsafe fn call(this: *const Self, lanes: *const array<u8, 8>, output_byte_offset: i32) {
        // Number of lanes after both inputs' lowest eight bytes were widened.
        let lanes_per_input = SIMD128_HALF_SIZE / 2;
        for output_lane in 0..lanes_per_input {
            let source_lane = *array::<u8, 8>::index_const(lanes, output_lane as usize);
            // Second widened vector's indices start after the first's indices.
            let source_offset = if (source_lane as i32) < lanes_per_input {
                source_lane as i32 * 2
            } else {
                SIMD128_SIZE + (source_lane as i32 - lanes_per_input) * 2
            } as u8;
            let replacement_byte_offset = output_byte_offset.wrapping_add(output_lane * 2);
            // Select each byte of the original lane.
            for byte in 0..2i32 {
                *array::<u8, 16>::index(
                    (*this).replacement_mask,
                    replacement_byte_offset.wrapping_add(byte) as usize,
                ) = source_offset.wrapping_add(byte as u8);
            }
        }
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, lanes: *const array<u8, 8>, output_byte_offset: i32);
}

impl Call for GetNarrowShuffleMaskClosure<1> {
    #[inline(always)]
    unsafe fn call(this: *const Self, lanes: *const array<u8, 8>, output_byte_offset: i32) {
        GetNarrowShuffleMaskClosure::<1>::call(this, lanes, output_byte_offset)
    }
}

impl Call for GetNarrowShuffleMaskClosure<2> {
    #[inline(always)]
    unsafe fn call(this: *const Self, lanes: *const array<u8, 8>, output_byte_offset: i32) {
        GetNarrowShuffleMaskClosure::<2>::call(this, lanes, output_byte_offset)
    }
}

impl WasmShuffleAnalyzer {
    /// Reduce low-half widens, lower/upper-half shuffles and narrowing with the
    /// same signedness into one shuffle of the byte or half-word inputs.
    pub unsafe fn process_narrow_shuffle(this: *mut Self, binop: *const Simd128BinopOp) {
        let mut low_widen_kind = Simd128UnaryOpKind::S128Not;
        match (*binop).kind {
            Simd128BinopOpKind::I8x16SConvertI16x8 => {
                low_widen_kind = Simd128UnaryOpKind::I16x8SConvertI8x16Low;
            }
            Simd128BinopOpKind::I8x16UConvertI16x8 => {
                low_widen_kind = Simd128UnaryOpKind::I16x8UConvertI8x16Low;
            }
            Simd128BinopOpKind::I16x8SConvertI32x4 => {
                low_widen_kind = Simd128UnaryOpKind::I32x4SConvertI16x8Low;
            }
            Simd128BinopOpKind::I16x8UConvertI32x4 => {
                low_widen_kind = Simd128UnaryOpKind::I32x4UConvertI16x8Low;
            }
            _ => return,
        }
        let graph = Self::input_graph(this);
        let lower = Operation::try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>(
            Graph::get(graph, Simd128BinopOp::left(binop).base),
        );
        let upper = Operation::try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>(
            Graph::get(graph, Simd128BinopOp::right(binop).base),
        );
        if lower.is_null()
            || upper.is_null()
            || !matches!((*lower).kind, Simd128ShuffleOpKind::I8x16)
            || !matches!((*upper).kind, Simd128ShuffleOpKind::I8x16)
            || Simd128ShuffleOp::left(lower).base.ne(Simd128ShuffleOp::left(upper).base)
            || Simd128ShuffleOp::right(lower).base.ne(Simd128ShuffleOp::right(upper).base)
        {
            return;
        }
        let ext1 = Operation::try_cast::<Simd128UnaryOp, { OperationT::<Simd128UnaryOp>::OPCODE as u8 }>(Graph::get(
            graph,
            Simd128ShuffleOp::left(lower).base,
        ));
        let ext2 = Operation::try_cast::<Simd128UnaryOp, { OperationT::<Simd128UnaryOp>::OPCODE as u8 }>(Graph::get(
            graph,
            Simd128ShuffleOp::right(lower).base,
        ));
        // Check the low-half widens' width and signedness matches the narrowing op.
        if ext1.is_null() || ext2.is_null() || (*ext1).kind != low_widen_kind || (*ext2).kind != low_widen_kind {
            return;
        }
        let lower_indices = array::<u8, 16>::data_const(&raw const (*lower).shuffle);
        let upper_indices = array::<u8, 16>::data_const(&raw const (*upper).shuffle);
        let mut lower_mask = array::<u8, 8> { __elems: [0; 8] };
        let mut upper_mask = array::<u8, 8> { __elems: [0; 8] };
        let replacement_mask: array<u8, 16> = if matches!(
            low_widen_kind,
            Simd128UnaryOpKind::I16x8SConvertI8x16Low | Simd128UnaryOpKind::I16x8UConvertI8x16Low
        ) {
            if !SimdShuffle::try_match16x8_shuffle(lower_indices, array::<u8, 8>::data(&raw mut lower_mask))
                || !SimdShuffle::try_match16x8_shuffle(upper_indices, array::<u8, 8>::data(&raw mut upper_mask))
            {
                return;
            }
            get_narrow_shuffle_mask::<1>(&raw const lower_mask, &raw const upper_mask)
        } else {
            if !SimdShuffle::try_match32x4_shuffle(lower_indices, array::<u8, 8>::data(&raw mut lower_mask))
                || !SimdShuffle::try_match32x4_shuffle(upper_indices, array::<u8, 8>::data(&raw mut upper_mask))
            {
                return;
            }
            get_narrow_shuffle_mask::<2>(&raw const lower_mask, &raw const upper_mask)
        };
        <SmallVector<NarrowShuffleCandidate, 4>>::push_back(
            &raw mut (*this).narrow_shuffle_candidates,
            NarrowShuffleCandidate {
                narrow: Graph::index(Self::input_graph(this), &raw const (*binop).base.base.base),
                left: Simd128UnaryOp::input(ext1).base,
                right: Simd128UnaryOp::input(ext2).base,
                shuffle: replacement_mask,
            },
        );
    }
}
