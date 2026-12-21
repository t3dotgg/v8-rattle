// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-shuffle-reducer.cc, src/compiler/turboshaft/wasm-shuffle-reducer.h

use crate::lib::algorithm::{all_of, copy, copy_n, copy_n_u8, find_ptr_wrap_iter_2, max_element, none_of};
use crate::lib::array::array;
use crate::lib::bit::bit_ceil;
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::span::span;
use crate::lib::unordered_map::{UnorderedMapOpIndexSimd128ReplaceLaneOp, UnorderedMapSimd128ReplaceLaneOp, eq};
use crate::lib::unordered_set::{UnorderedSetOpIndexZoneAllocator, UnorderedSetOperation};
use crate::lib::utility::{pair, swap_mut};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::template_meta_programming::list::List1;
use crate::src::codegen::machine_type::element_size_in_bytes;
use crate::src::common::globals::{SIMD128_HALF_SIZE, SIMD128_SIZE};
use crate::src::compiler::backend::simd_shuffle::{CanonicalShuffle, SimdShuffle};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceWasmShuffleReducer, AssemblerWasmShuffleReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{BlockIndex, ConstOrV, OpIndex, Simd128, V, Word64, ne};
use crate::src::compiler::turboshaft::operations::{
    LoadOp, Operation, OperationT, PhiOp, Simd128BinopOp, Simd128BinopOpKind, Simd128ExtractLaneOp,
    Simd128ExtractLaneOpKind, Simd128LaneMemoryOp, Simd128LaneMemoryOpMode, Simd128LoadPairDeinterleaveOpKind,
    Simd128ReduceOp, Simd128ReduceOpKind, Simd128ReplaceLaneOp, Simd128ReplaceLaneOpKind, Simd128ShiftOp,
    Simd128ShiftOpKind, Simd128ShuffleOp, Simd128ShuffleOpKind, Simd128TernaryOp, Simd128TernaryOpKind, Simd128UnaryOp,
    Simd128UnaryOpKind, cannot_swap_operations, cannot_swap_trapping_loads, should_skip_operation,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::use_map::Simd128UseMap;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::lib::algorithm::{min_element, transform_u8};
use crate::src::copies::lib::iterator::ne_op_index_iterator;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    SmallZoneVector, ZoneUnorderedMapOpIndexSimd128ReplaceLaneOp, ZoneUnorderedMapSimd128ReplaceLaneOp,
    ZoneUnorderedSetOpIndex, ZoneUnorderedSetOperation, ZoneVector,
};
use rt::{Place as _, Ptr, Text as _};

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
        // DCHECK(base::bits::is_power_of_two(num_bytes));
        rt::dcheck!(num_bytes >= 1);
        rt::dcheck!(num_bytes as i32 <= SIMD128_SIZE);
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
    pub unsafe fn low_from_total_bytes(total_bytes: u8) -> Self { Self::low_with_num_bytes(bit_ceil(total_bytes)) }

    #[inline]
    pub unsafe fn low_from_lane(bytes_per_lane: u8, lane_index: u8) -> Self {
        let total_bytes = bytes_per_lane.wrapping_mul(lane_index.wrapping_add(1));
        Self::low_from_total_bytes(total_bytes)
    }

    #[inline]
    pub unsafe fn low_from_max_shuffle_index(index: u8) -> Self {
        Self::low_with_num_bytes(bit_ceil((1 + index as i32 % SIMD128_SIZE) as u8))
    }

    /// Halve the number of demanded low bytes, to a limit.
    #[inline]
    pub unsafe fn halve_with_limit(&self, min_bytes: u8) {
        rt::dcheck!(min_bytes >= 1);
        // DCHECK(base::bits::is_power_of_two(min_bytes));
        if self.bytes() <= min_bytes {
            return;
        }
        self.m().bytes >>= 1;
    }

    #[inline]
    pub unsafe fn max(&self, demanded: Self) {
        if demanded.bytes() > self.bytes() {
            self.m().bytes = demanded.bytes();
            // DCHECK(base::bits::is_power_of_two(bytes()));
            rt::dcheck!(self.bytes() >= 1);
            rt::dcheck!(self.bytes() as i32 <= SIMD128_SIZE);
        }
    }

    #[inline]
    pub unsafe fn widen_to_lane_boundary(&self, bytes_per_lane: u8) {
        // DCHECK(base::bits::is_power_of_two(bytes_per_lane));
        rt::dcheck!(bytes_per_lane >= 1);
        rt::dcheck!(bytes_per_lane as i32 <= SIMD128_SIZE);
        // DCHECK(base::bits::is_power_of_two(bytes()));
        self.m().bytes = self.bytes.max(bytes_per_lane);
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
    pub phase_zone: Ptr<Zone>,
    pub input_graph: Ptr<Graph>,
    pub demanded_bytes: ZoneVector<pair<Ptr<Operation>, DemandedBytes>>,
    pub to_revisit: ZoneVector<MultiUserBits>,
    pub visited: ZoneUnorderedSetOperation,
    pub demanded_limit_reached: bool,
    pub revisit_limit_reached: bool,
}

impl DemandedByteAnalysis {
    #[inline]
    pub unsafe fn destroy(&self) { self.visited.destroy(); }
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
    pub op: Ptr<Operation>,
    pub demand: DemandState,
    pub num_users: u32,
}

impl MultiUserBits {
    #[inline]
    pub unsafe fn new(op: Ptr<Operation>, demand: DemandState, num_users: u32) -> Self {
        Self { op, demand, num_users }
    }

    #[inline]
    pub unsafe fn op(self) -> Ptr<Operation> { self.op }

    #[inline]
    pub unsafe fn demand(self) -> DemandState { self.demand }

    #[inline]
    pub unsafe fn num_users(self) -> u32 { self.num_users }

    #[inline]
    pub unsafe fn add(&self, demand: DemandState) {
        self.demand.bytes.max(demand.bytes);
        self.m().demand.pass_thru_depth = self.demand.pass_thru_depth.max(demand.pass_thru_depth);
        self.m().num_users = self.num_users.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn found_all_users(self) -> bool {
        !self.op().saturated_use_count.is_saturated() && self.op().saturated_use_count.is(self.num_users() as i32)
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
        !eq_wrap_iter(
            find_ptr_wrap_iter_2(UNARY_LOW_HALF_OPS.p().begin(), UNARY_LOW_HALF_OPS.p().end(), kind),
            UNARY_LOW_HALF_OPS.p().end(),
        )
    }

    #[inline]
    pub unsafe fn is_binary_low_half_op(kind: Simd128BinopOpKind) -> bool {
        !eq_wrap_iter(
            find_ptr_wrap_iter_2(BINARY_LOW_HALF_OPS.p().begin(), BINARY_LOW_HALF_OPS.p().end(), kind),
            BINARY_LOW_HALF_OPS.p().end(),
        )
    }

    #[inline]
    pub unsafe fn is_unary_pass_thru_op(kind: Simd128UnaryOpKind) -> bool {
        FlagValues::FUTURE_WASM_SIMD_OPT.to_value() && Simd128UnaryOp::is_lane_wise(kind)
    }

    #[inline]
    pub unsafe fn is_binary_pass_thru_op(kind: Simd128BinopOpKind) -> bool {
        FlagValues::FUTURE_WASM_SIMD_OPT.to_value() && Simd128BinopOp::is_lane_wise(kind)
    }

    #[inline]
    pub unsafe fn is_shift_pass_thru_op(kind: Simd128ShiftOpKind) -> bool {
        FlagValues::FUTURE_WASM_SIMD_OPT.to_value() && Simd128ShiftOp::is_lane_wise(kind)
    }

    #[inline]
    pub unsafe fn is_ternary_pass_thru_op(kind: Simd128TernaryOpKind) -> bool {
        FlagValues::FUTURE_WASM_SIMD_OPT.to_value() && Simd128TernaryOp::is_lane_wise(kind)
    }

    #[inline]
    pub unsafe fn construct(&self, phase_zone: Ptr<Zone>, input_graph: Ptr<Graph>) {
        self.m().phase_zone = phase_zone;
        self.m().input_graph = input_graph;
        self.m().demanded_bytes = ZoneVector::<pair<Ptr<Operation>, DemandedBytes>>::new(self.phase_zone);
        self.m().to_revisit = ZoneVector::<MultiUserBits>::new(self.phase_zone);
        self.visited.construct(self.phase_zone, 0);
        self.m().demanded_limit_reached = false;
        self.m().revisit_limit_reached = false;
    }

    #[inline]
    pub unsafe fn add(&self, node: OpIndex, demanded: DemandedBytes) {
        self.add_demand_state(node, DemandState { bytes: demanded, pass_thru_depth: 0 });
    }

    #[inline]
    pub unsafe fn record_op(&self, op: Ptr<Operation>, demanded: DemandedBytes) {
        self.record_op_demand_state(op, DemandState { bytes: demanded, pass_thru_depth: 0 });
    }

    #[inline]
    pub unsafe fn add_op(&self, op: Ptr<Simd128UnaryOp>, demanded: DemandedBytes) {
        self.add_op_demand_state(op, DemandState { bytes: demanded, pass_thru_depth: 0 });
    }

    #[inline]
    pub unsafe fn add_op_simd128_binop_op(&self, op: Ptr<Simd128BinopOp>, demanded: DemandedBytes) {
        self.add_op_simd128_binop_op_demand_state(op, DemandState { bytes: demanded, pass_thru_depth: 0 });
    }

    #[inline]
    pub unsafe fn add_op_simd128_extract_lane_op(&self, op: Ptr<Simd128ExtractLaneOp>, demanded: DemandedBytes) {
        self.add_op_simd128_extract_lane_op_demand_state(op, DemandState { bytes: demanded, pass_thru_depth: 0 });
    }

    #[inline]
    pub unsafe fn add_op_simd128_lane_memory_op(&self, op: Ptr<Simd128LaneMemoryOp>, demanded: DemandedBytes) {
        self.add_op_simd128_lane_memory_op_demand_state(op, DemandState { bytes: demanded, pass_thru_depth: 0 });
    }

    #[inline]
    pub unsafe fn demanded_bytes(&self) -> Ptr<ZoneVector<pair<Ptr<Operation>, DemandedBytes>>> {
        self.demanded_bytes.p()
    }

    #[inline]
    pub unsafe fn input_graph(&self) -> Ptr<Graph> { self.input_graph }

    #[inline]
    pub unsafe fn visited(&self, op: Ptr<Operation>) -> bool {
        UnorderedSetOperation::count(&self.visited, op.p()) != 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleAnalyzer {
    pub phase_zone: Ptr<Zone>,
    pub input_graph: Ptr<Graph>,
    pub demanded_byte_analysis: DemandedByteAnalysis,
    pub use_map: Ptr<Simd128UseMap>,
    pub shuffles_to_shift: SmallZoneVector<ShuffleWindow, 8>,
    pub shuffles_to_read_shifted: SmallZoneVector<ShuffleWindow, 8>,
    pub load_lane_candidates: ZoneUnorderedMapSimd128ReplaceLaneOp,
    pub load_lanes: ZoneUnorderedMapOpIndexSimd128ReplaceLaneOp,
    pub even_64x2_shuffles: SmallZoneVector<Ptr<Simd128ShuffleOp>, 8>,
    pub odd_64x2_shuffles: SmallZoneVector<Ptr<Simd128ShuffleOp>, 8>,
    pub even_32x4_shuffles: SmallZoneVector<Ptr<Simd128ShuffleOp>, 8>,
    pub odd_32x4_shuffles: SmallZoneVector<Ptr<Simd128ShuffleOp>, 8>,
    pub even_16x8_shuffles: SmallZoneVector<Ptr<Simd128ShuffleOp>, 8>,
    pub odd_16x8_shuffles: SmallZoneVector<Ptr<Simd128ShuffleOp>, 8>,
    pub even_8x16_shuffles: SmallZoneVector<Ptr<Simd128ShuffleOp>, 8>,
    pub odd_8x16_shuffles: SmallZoneVector<Ptr<Simd128ShuffleOp>, 8>,
    pub deinterleave_load_candidates: SmallVector<DeinterleaveLoadCandidate, 8>,
    pub dot_candidate_nodes: ZoneUnorderedSetOpIndex,
    pub dot_candidates: SmallVector<DotCandidate, 4>,
    pub narrow_shuffle_candidates: SmallVector<NarrowShuffleCandidate, 4>,
}

impl WasmShuffleAnalyzer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.narrow_shuffle_candidates.destroy();
        self.dot_candidates.destroy();
        self.dot_candidate_nodes.destroy();
        self.deinterleave_load_candidates.destroy();
        self.load_lanes.destroy();
        self.load_lane_candidates.destroy();
        self.demanded_byte_analysis.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeinterleaveLoadCandidate {
    pub kind: Simd128LoadPairDeinterleaveOpKind,
    pub left: Ptr<LoadOp>,
    pub right: Ptr<LoadOp>,
    pub even_shfop: Ptr<Simd128ShuffleOp>,
    pub odd_shfop: Ptr<Simd128ShuffleOp>,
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
    pub shuffle: Ptr<Simd128ShuffleOp>,
    pub begin_index: u8,
    pub demanded: DemandedBytes,
}

impl ShuffleWindow {
    #[inline]
    // DCHECK(begin_index < SIMD128_SIZE);
    pub unsafe fn new(shuffle: Ptr<Simd128ShuffleOp>, begin_index: u8, demanded: DemandedBytes) -> Self {
        Self { shuffle, begin_index, demanded }
    }

    /// Calculate DemandedBytes of the input from the span of indices that
    /// this shuffle uses.
    #[inline]
    pub unsafe fn input_demanded(self) -> DemandedBytes {
        // Check that the range covered by this window is exclusively reading from
        // either the left or right input.
        // DCHECK(std::all_of(begin(), end(), [](uint8_t i) { return in_range(i, ShuffleSide::kLeft); }) ||
        //     std::all_of(begin(), end(), [](uint8_t i) { return in_range(i, ShuffleSide::kRight); }));
        let input_msb = *max_element(self.begin(), self.end());
        rt::dcheck!((input_msb as i32 - self.lowest_input_byte() as i32) < SIMD128_SIZE);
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
    pub unsafe fn read_shifted(self, shuffle: Ptr<array<u8, 16>>) {
        let base = if self.lowest_input_byte() as i32 >= SIMD128_SIZE { SIMD128_SIZE } else { 0i32 } as u8;
        let input_lsb = self.lowest_input_byte();
        transform_u8(
            self.begin(),
            self.end(),
            shuffle.begin_mut().add(self.begin_index() as isize),
            move |original: u8| base as i32 + original as i32 - input_lsb as i32,
        );
    }

    #[inline]
    pub unsafe fn shift(self, shuffle: Ptr<array<u8, 16>>) {
        copy_n_u8(
            shuffle.begin_mut().add(self.begin_index() as isize),
            self.output_demanded().bytes(),
            shuffle.begin_mut(),
        );
    }

    /// The least-significant byte of the input which is used by the shuffle, in
    /// the inclusive range: 0-31.
    #[inline]
    pub unsafe fn lowest_input_byte(self) -> u8 { *min_element(self.begin(), self.end()) }

    /// Pointer to the beginning of the window.
    #[inline]
    pub unsafe fn begin(self) -> Ptr<u8> { self.shuffle.shuffle.data().offset(self.begin_index() as isize) }

    /// Pointer to the past-the-end element of the window.
    #[inline]
    pub unsafe fn end(self) -> Ptr<u8> {
        if self.begin_index() as i32 + self.output_demanded().bytes() as i32 >= SIMD128_SIZE {
            return self.shuffle().shuffle.data().offset(SIMD128_SIZE as isize);
        }
        self.begin().offset(self.output_demanded().bytes() as isize)
    }

    /// The index into the shuffle byte array.
    #[inline]
    pub unsafe fn begin_index(self) -> u8 { self.begin_index }

    #[inline]
    pub unsafe fn shuffle(self) -> Ptr<Simd128ShuffleOp> { self.shuffle }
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
    pub input_graph: Ptr<Graph>,
    /// The set of i32x4_dot_i8x16_s operations that we've previously discovered
    /// in a different search.
    pub existing_dot_candidates: Ptr<ZoneUnorderedSetOpIndex>,
    pub phase_zone: Ptr<Zone>,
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
    pub unsafe fn input_graph(&self) -> Ptr<Graph> { self.input_graph }
}

impl WasmShuffleAnalyzer {
    #[inline]
    pub unsafe fn get_dot_candidate(&self, node: OpIndex) -> optional_3<DotCandidate> {
        for candidate in rt::each(self.dot_candidates.begin_mut(), self.dot_candidates.end_mut()) {
            if candidate.dot.eq(node) {
                return optional_3::from_value_2(*candidate);
            }
        }
        optional_3::new()
    }

    #[inline]
    pub unsafe fn get_narrow_shuffle_candidate(&self, node: OpIndex) -> optional_3<NarrowShuffleCandidate> {
        for candidate in rt::each(self.narrow_shuffle_candidates.begin(), self.narrow_shuffle_candidates.end()) {
            if candidate.narrow.eq(node) {
                return optional_3::from_value_4(candidate);
            }
        }
        optional_3::new()
    }

    #[inline]
    pub unsafe fn construct(&self, phase_zone: Ptr<Zone>, input_graph: Ptr<Graph>) {
        self.m().phase_zone = phase_zone;
        self.m().input_graph = input_graph;
        self.demanded_byte_analysis.construct(self.phase_zone, self.input_graph);
        self.m().use_map = Ptr::null();
        self.shuffles_to_shift.construct::<{ INLINE_SIZE_8 }>(self.phase_zone);
        self.shuffles_to_read_shifted.construct::<{ INLINE_SIZE_8 }>(self.phase_zone);
        self.load_lane_candidates.construct(self.phase_zone, 0);
        self.load_lanes.construct(self.phase_zone, 0);
        self.even_64x2_shuffles.construct::<{ INLINE_SIZE_8 }>(self.phase_zone);
        self.odd_64x2_shuffles.construct::<{ INLINE_SIZE_8 }>(self.phase_zone);
        self.even_32x4_shuffles.construct::<{ INLINE_SIZE_8 }>(self.phase_zone);
        self.odd_32x4_shuffles.construct::<{ INLINE_SIZE_8 }>(self.phase_zone);
        self.even_16x8_shuffles.construct::<{ INLINE_SIZE_8 }>(self.phase_zone);
        self.odd_16x8_shuffles.construct::<{ INLINE_SIZE_8 }>(self.phase_zone);
        self.even_8x16_shuffles.construct::<{ INLINE_SIZE_8 }>(self.phase_zone);
        self.odd_8x16_shuffles.construct::<{ INLINE_SIZE_8 }>(self.phase_zone);
        self.deinterleave_load_candidates.construct();
        self.dot_candidate_nodes.construct(self.phase_zone, 0);
        self.dot_candidates.construct();
        self.narrow_shuffle_candidates.construct();
    }

    #[inline]
    pub unsafe fn should_reduce(&self) -> bool {
        !self.demanded_byte_analysis.demanded_bytes().empty()
            || !self.dot_candidates.empty()
            || !self.narrow_shuffle_candidates.empty()
            || !self.deinterleave_load_candidates.empty()
            || !UnorderedMapSimd128ReplaceLaneOp::empty(&self.load_lane_candidates)
            || !self.shuffles_to_read_shifted.empty()
            || !self.shuffles_to_shift.empty()
    }

    #[inline]
    pub unsafe fn ops_to_reduce(&self) -> Ptr<ZoneVector<pair<Ptr<Operation>, DemandedBytes>>> {
        self.demanded_byte_analysis.demanded_bytes()
    }

    #[inline]
    pub unsafe fn get_demanded_bytes(&self, op: Ptr<Operation>) -> DemandedBytes {
        let range = self.ops_to_reduce();
        for at_1 in rt::each(range.begin(), range.end()) {
            let parts = at_1;
            let narrow_op = parts.first.p();
            let bytes = parts.second.p();
            if op == *narrow_op {
                return *bytes;
            }
        }
        DemandedBytes::all()
    }

    #[inline]
    pub unsafe fn add_load_lane_candidate(&self, load: Ptr<LoadOp>, replace: Ptr<Simd128ReplaceLaneOp>) {
        *UnorderedMapSimd128ReplaceLaneOp::index_copy(&self.load_lane_candidates, load.p()).m() = replace;
    }

    #[inline]
    pub unsafe fn is_load_lane_candidate(&self, op: Ptr<LoadOp>) -> optional_2<Ptr<Simd128ReplaceLaneOp>> {
        let it = UnorderedMapSimd128ReplaceLaneOp::find_mut_2(&self.load_lane_candidates, Ptr::to(&mut { op }));
        if !eq(it, UnorderedMapSimd128ReplaceLaneOp::end_mut(&self.load_lane_candidates)) {
            return optional_2::from_value_2(it.second);
        }
        optional_2::new()
    }

    #[inline]
    pub unsafe fn get_merged_load_replace_lane(&self, op: Ptr<Simd128ReplaceLaneOp>) -> optional_3<OpIndex> {
        let it = UnorderedMapOpIndexSimd128ReplaceLaneOp::find_mut_2(&self.load_lanes, Ptr::to(&mut { op }));
        if !eq(it, UnorderedMapOpIndexSimd128ReplaceLaneOp::end_mut(&self.load_lanes)) {
            return optional_3::from_value_2(it.second);
        }
        optional_3::new()
    }

    #[inline]
    pub unsafe fn record_load_lane(&self, replace: Ptr<Simd128ReplaceLaneOp>, load_lane: OpIndex) {
        *UnorderedMapOpIndexSimd128ReplaceLaneOp::index_copy(&self.load_lanes, replace.p()).m() = load_lane;
    }

    #[inline]
    pub unsafe fn find_shift_window(&self, shuffle: Ptr<Simd128ShuffleOp>) -> Ptr<ShuffleWindow> {
        for window in rt::each(self.shuffles_to_shift.begin(), self.shuffles_to_shift.end()) {
            if window.shuffle() == shuffle {
                return window;
            }
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn is_shuffle_to_shift(&self, shuffle: Ptr<Simd128ShuffleOp>) -> bool {
        !self.find_shift_window(shuffle).is_null()
    }

    #[inline]
    pub unsafe fn shuffles_to_shift(&self) -> Ptr<SmallZoneVector<ShuffleWindow, 8>> { self.shuffles_to_shift.p() }

    #[inline]
    pub unsafe fn shuffles_to_read_shifted(&self, ret: Ptr<SmallZoneVector<ShuffleWindow, 8>>) {
        ret.construct_copy(self.shuffles_to_read_shifted.p());
    }

    #[inline]
    pub unsafe fn input_graph(&self) -> Ptr<Graph> { self.input_graph }

    #[inline]
    pub unsafe fn get_other_shuffle_user(
        &self,
        left: Ptr<LoadOp>,
        right: Ptr<LoadOp>,
        shuffles: Ptr<SmallZoneVector<Ptr<Simd128ShuffleOp>, 8>>,
    ) -> optional_2<Ptr<Simd128ShuffleOp>> {
        for shuffle in rt::values(shuffles.begin(), shuffles.end()) {
            let shuffle_left = (*self.input_graph().get(shuffle.left().base)).cast::<LoadOp>();
            let shuffle_right = (*self.input_graph().get(shuffle.right().base)).cast::<LoadOp>();
            if shuffle_left == left && shuffle_right == right {
                return optional_2::from_value(shuffle);
            }
        }
        optional_2::new()
    }
}

impl rt::Destroy for WasmShuffleAnalyzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmShuffleAnalyzer) { WasmShuffleAnalyzer::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleReducer {
    pub base: EmitProjectionReducer<AssemblerOpInterfaceWasmShuffleReducer>,
    pub analyzer: Ptr<WasmShuffleAnalyzer>,
    pub combined_loads: SmallVector<DeinterleaveLoad, 8>,
    pub deinterleave_load_shuffles: SmallVector<DeinterleaveLoadShuffle, 8>,
}

rt::derives!(WasmShuffleReducer, base: EmitProjectionReducer<AssemblerOpInterfaceWasmShuffleReducer>);

impl WasmShuffleReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<AssemblerOpInterfaceWasmShuffleReducer>::construct(self);
        self.m().analyzer = Ptr::null();
        self.combined_loads.construct();
        self.deinterleave_load_shuffles.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.deinterleave_load_shuffles.destroy();
        self.combined_loads.destroy();
        EmitProjectionReducer::<AssemblerOpInterfaceWasmShuffleReducer>::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerWasmShuffleReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn analyze(&self) {
        let data = self.asm().data();
        if data.has_wasm_shuffle_analyzer() {
            self.m().analyzer = data.wasm_shuffle_analyzer();
        } else {
            let phase_zone = self.asm().phase_zone();
            self.m().analyzer = phase_zone.make_wasm_shuffle_analyzer(phase_zone, self.asm().input_graph());
            self.analyzer.run();
        }
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_binop(&self, ig_index: OpIndex, binop: Ptr<Simd128BinopOp>) -> OpIndex {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let maybe_dot = self.analyzer.get_dot_candidate(ig_index);
            if maybe_dot.to_bool() {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmShuffleReducer)
                    .simd128_binop(
                        V::from_op_index(
                            rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>)
                                .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmShuffleReducer>(
                                    maybe_dot.arrow_mut().left,
                                    -1,
                                ),
                        ),
                        V::from_op_index(
                            rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>)
                                .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmShuffleReducer>(
                                    maybe_dot.arrow_mut().right,
                                    -1,
                                ),
                        ),
                        Simd128BinopOpKind::I32x4DotI8x16S,
                    )
                    .base;
            }
            let maybe_shuffle = self.analyzer.get_narrow_shuffle_candidate(ig_index);
            if maybe_shuffle.to_bool_2() {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmShuffleReducer)
                    .simd128_shuffle_u8(
                        V::from_op_index(
                            rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>)
                                .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmShuffleReducer>(
                                    maybe_shuffle.left,
                                    -1,
                                ),
                        ),
                        V::from_op_index(
                            rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>)
                                .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmShuffleReducer>(
                                    maybe_shuffle.right,
                                    -1,
                                ),
                        ),
                        Simd128ShuffleOpKind::I8x16,
                        maybe_shuffle.shuffle,
                    )
                    .base;
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceWasmShuffleReducer>::reduce_input_graph_simd128_binop::<
            AssemblerWasmShuffleReducer,
            List1,
            Self,
        >(self, ig_index, binop)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_replace_lane(
        &self,
        ig_index: OpIndex,
        replace_lane: Ptr<Simd128ReplaceLaneOp>,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let load_lane = self.analyzer.get_merged_load_replace_lane(replace_lane);
            if load_lane.to_bool() {
                return *load_lane.value_mut();
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceWasmShuffleReducer>::reduce_input_graph_simd128_replace_lane::<
            AssemblerWasmShuffleReducer,
            List1,
            Self,
        >(self, ig_index, replace_lane)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load(&self, ig_index: OpIndex, load: Ptr<LoadOp>) -> OpIndex {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let maybe_replace_lane = self.analyzer.is_load_lane_candidate(load);
            if maybe_replace_lane.to_bool() {
                let replace_lane = *maybe_replace_lane.value_mut();
                let og_into = rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>)
                    .map_to_new_graph_v::<true, _, AssemblerWasmShuffleReducer>((*replace_lane).into_(), -1)
                    .base;
                if og_into.valid() {
                    let base = V::<Word64>::from_op_index(
                        rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>)
                            .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmShuffleReducer>(
                                load.base(),
                                -1,
                            ),
                    );
                    let mut index: V<Word64>;
                    if load.index().has_value() {
                        index = V::<Word64>::from_op_index(
                            rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>)
                                .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerWasmShuffleReducer>(
                                    load.index().value(),
                                    -1,
                                ),
                        );
                        if load.offset != 0 {
                            index = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmShuffleReducer)
                                .word_ptr_add(
                                    ConstOrV::from_v(index),
                                    ConstOrV::<Word64, usize, optional_2<usize>>::new(load.offset as usize),
                                );
                        }
                    } else {
                        index = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmShuffleReducer)
                            .int_ptr_constant(load.offset as isize);
                    }
                    // DCHECK_EQ(load.element_size_log2, 0);
                    let lane_kind = Simd128LaneMemoryOp::lane_kind_from_bytes(load.loaded_rep.size_in_bytes());
                    let load_lane = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmShuffleReducer)
                        .simd128_lane_memory(
                            base,
                            index,
                            V::from_op_index(og_into),
                            Simd128LaneMemoryOpMode::Load,
                            load.kind,
                            lane_kind,
                            replace_lane.lane,
                            0,
                        );
                    self.analyzer.record_load_lane(replace_lane, load_lane);
                    return load_lane;
                }
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceWasmShuffleReducer>::reduce_input_graph_load_load_op::<
            AssemblerWasmShuffleReducer,
            List1,
        >(self, ig_index, load)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_shuffle(
        &self,
        ig_index: OpIndex,
        shuffle: Ptr<Simd128ShuffleOp>,
    ) -> OpIndex {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if !matches!(shuffle.kind, Simd128ShuffleOpKind::I8x16) {
                break 'no_change;
            }
            let og_left = rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>)
                .map_to_new_graph_v::<false, _, AssemblerWasmShuffleReducer>(shuffle.left(), -1);
            let og_right = rt::base_after!(self.asm(), AssemblerData, GraphVisitor<Self>)
                .map_to_new_graph_v::<false, _, AssemblerWasmShuffleReducer>(shuffle.right(), -1);
            let mut shuffle_bytes = array::<u8, 16> { __elems: [0; 16] };
            copy(shuffle.shuffle.begin(), shuffle.shuffle.end(), shuffle_bytes.begin_mut());
            let demanded_bytes = self.analyzer.get_demanded_bytes(shuffle.base.base.base.p());
            let mut emit_new_shuffle = !demanded_bytes.is_low(SIMD128_SIZE as u8);
            // For the shuffles that have shifted shuffles as operands, we need to
            // update the shuffle to read from the LSBs.
            {
                rt::local!(SmallZoneVector<ShuffleWindow, 8>, range = self.analyzer.shuffles_to_read_shifted());
                for shuffle_window in rt::each(range.begin(), range.end()) {
                    if shuffle_window.shuffle() == shuffle {
                        // Update the shuffle bytes to read the shifted input.
                        shuffle_window.read_shifted(shuffle_bytes.p());
                        emit_new_shuffle = true;
                    }
                }
            }
            // For 'shifted' shuffles, the ones that are operands to other shuffles,
            // we move the demanded elements into the LSBs. This must happen after
            // updating reads from shifted inputs, because a shuffle can itself be both
            // the output shuffle of an inner shuffle-of-shuffle reduction and the input
            // shuffle of an outer one.
            let range = self.analyzer.shuffles_to_shift();
            for shuffle_window in rt::each(range.begin(), range.end()) {
                if shuffle_window.shuffle() == shuffle {
                    shuffle_window.shift(shuffle_bytes.p());
                    emit_new_shuffle = true;
                }
            }
            if emit_new_shuffle {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmShuffleReducer)
                    .simd128_shuffle(og_left, og_right, demanded_bytes.get_shuffle_kind(), shuffle_bytes.data_mut())
                    .base;
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceWasmShuffleReducer>::reduce_input_graph_simd128_shuffle::<
            AssemblerWasmShuffleReducer,
            List1,
            Self,
        >(self, ig_index, shuffle)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeinterleaveLoadShuffle {
    pub shuffle: Ptr<Simd128ShuffleOp>,
    pub og_index: OpIndex,
    pub result_index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeinterleaveLoad {
    pub load: Ptr<LoadOp>,
    pub og_index: OpIndex,
}

macro_rules! trace {
    ($a:expr, $a_2:expr, $a_3:expr) => {
        if crate::src::flags::flags::V8_FLAGS.trace_wasm_simd_shuffle.to_value() {
            crate::src::utils::utils::printf($a, rt::va!($a_2, $a_3));
        }
    };
    ($a:expr, $a_2:expr) => {
        if crate::src::flags::flags::V8_FLAGS.trace_wasm_simd_shuffle.to_value() {
            crate::src::utils::utils::printf($a, rt::va!($a_2));
        }
    };
    ($a:expr) => {
        if crate::src::flags::flags::V8_FLAGS.trace_wasm_simd_shuffle.to_value() {
            crate::src::utils::utils::printf($a, rt::va!());
        }
    };
}
pub(crate) use trace;

impl DemandedByteAnalysis {
    pub unsafe fn add_demand_state(&self, node: OpIndex, demand: DemandState) {
        let op = self.input_graph().get(node);
        // We're trying to find out which SIMD bytes of op are used. If op has more
        // than a single user we will have to visit it multiple times. Both `Record`
        // methods will attempt to recursively add more operations.
        if op.saturated_use_count.is(1) {
            self.record_op_demand_state(op, demand);
        } else {
            self.record_partial_op(op, demand);
        }
    }

    pub unsafe fn add_op_demand_state(&self, unop: Ptr<Simd128UnaryOp>, mut demand: DemandState) {
        if self.visited(unop.base.base.base.p()) {
            return;
        }
        UnorderedSetOperation::insert(&self.visited, Ptr::to(&mut unop.base.base.base.p()));
        if Self::is_unary_low_half_op(unop.kind) {
            demand.bytes.halve_with_limit(element_size_in_bytes(unop.input_element_rep()) as u8);
            self.add_demand_state(unop.input().base, demand);
        } else if Self::is_unary_pass_thru_op(unop.kind) {
            if !self.try_search_through_pass_thru(
                unop.base.base.base.p(),
                demand.p(),
                element_size_in_bytes(unop.input_element_rep()) as u8,
            ) {
                return;
            }
            self.add_demand_state(unop.input().base, demand);
        }
    }

    pub unsafe fn add_op_simd128_binop_op_demand_state(&self, binop: Ptr<Simd128BinopOp>, mut demand: DemandState) {
        if self.visited(binop.base.base.base.p()) {
            return;
        }
        UnorderedSetOperation::insert(&self.visited, Ptr::to(&mut binop.base.base.base.p()));
        if Self::is_binary_low_half_op(binop.kind) {
            demand.bytes.halve_with_limit(element_size_in_bytes(binop.input_element_rep()) as u8);
            self.add_demand_state(binop.left().base, demand);
            self.add_demand_state(binop.right().base, demand);
        } else if Self::is_binary_pass_thru_op(binop.kind) {
            if !self.try_search_through_pass_thru(
                binop.base.base.base.p(),
                demand.p(),
                element_size_in_bytes(binop.input_element_rep()) as u8,
            ) {
                return;
            }
            self.add_demand_state(binop.left().base, demand);
            self.add_demand_state(binop.right().base, demand);
        }
    }

    pub unsafe fn add_op_simd128_extract_lane_op_demand_state(
        &self,
        extract_op: Ptr<Simd128ExtractLaneOp>,
        mut demand: DemandState,
    ) {
        if self.visited(extract_op.base.base.base.p()) {
            return;
        }
        UnorderedSetOperation::insert(&self.visited, Ptr::to(&mut extract_op.base.base.base.p()));
        // F16 isn't supported yet because the element rep is Float32.
        if matches!(extract_op.kind, Simd128ExtractLaneOpKind::F16x8) {
            return;
        }
        let elem_size = element_size_in_bytes(Simd128ExtractLaneOp::element_rep(extract_op.kind)) as u8;
        demand.bytes = DemandedBytes::low_from_lane(elem_size, extract_op.lane);
        if V8_FLAGS.trace_wasm_simd_shuffle.to_value() {
            printf(
                c"ExtractOp %d extracts lane %d, of size %d, so demands: %#04x\n".p(),
                rt::va!(
                    self.input_graph().index(extract_op.base.base.base.p()).id(),
                    extract_op.lane as i32,
                    elem_size as i32,
                    demand.bytes.bytes() as u32
                ),
            );
        }
        self.add_demand_state(extract_op.input().base, demand);
    }

    pub unsafe fn add_op_simd128_lane_memory_op_demand_state(
        &self,
        lane_op: Ptr<Simd128LaneMemoryOp>,
        mut demand: DemandState,
    ) {
        if self.visited(lane_op.base.base.base.p()) {
            return;
        }
        UnorderedSetOperation::insert(&self.visited, Ptr::to(&mut lane_op.base.base.base.p()));
        if matches!(lane_op.mode, Simd128LaneMemoryOpMode::Store) {
            demand.bytes = DemandedBytes::low_from_lane(lane_op.lane_size(), lane_op.lane);
            if V8_FLAGS.trace_wasm_simd_shuffle.to_value() {
                printf(
                    c"LaneMemoryOp %d stores lane %d, of size %d, so demands: %#04x\n".p(),
                    rt::va!(
                        self.input_graph().index(lane_op.base.base.base.p()).id(),
                        lane_op.lane as i32,
                        lane_op.lane_size() as i32,
                        demand.bytes.bytes() as u32
                    ),
                );
            }
            self.add_demand_state(lane_op.value(), demand);
        }
    }

    pub unsafe fn add_op_simd128_shift_op(&self, shiftop: Ptr<Simd128ShiftOp>, mut demand: DemandState) {
        if self.visited(shiftop.base.base.base.p()) {
            return;
        }
        UnorderedSetOperation::insert(&self.visited, Ptr::to(&mut shiftop.base.base.base.p()));
        if Self::is_shift_pass_thru_op(shiftop.kind) {
            if !self.try_search_through_pass_thru(
                shiftop.base.base.base.p(),
                demand.p(),
                element_size_in_bytes(shiftop.input_element_rep()) as u8,
            ) {
                return;
            }
            self.add_demand_state(shiftop.input().base, demand);
        }
    }

    pub unsafe fn add_op_simd128_ternary_op(&self, ternary: Ptr<Simd128TernaryOp>, mut demand: DemandState) {
        if self.visited(ternary.base.base.base.p()) {
            return;
        }
        UnorderedSetOperation::insert(&self.visited, Ptr::to(&mut ternary.base.base.base.p()));
        if Self::is_ternary_pass_thru_op(ternary.kind) {
            if !self.try_search_through_pass_thru(
                ternary.base.base.base.p(),
                demand.p(),
                element_size_in_bytes(ternary.input_element_rep()) as u8,
            ) {
                return;
            }
            self.add_demand_state(ternary.first().base, demand);
            self.add_demand_state(ternary.second().base, demand);
            self.add_demand_state(ternary.third().base, demand);
        }
    }

    pub unsafe fn record_op_demand_state(&self, op: Ptr<Operation>, mut demand: DemandState) {
        // Don't record it if we can't reduce it.
        if demand.bytes.is_all() {
            return;
        }
        let unop = op.try_cast::<Simd128UnaryOp, { OperationT::<Simd128UnaryOp>::OPCODE as u8 }>();
        if !unop.is_null() {
            self.add_op_demand_state(unop, demand);
        } else {
            let binop = op.try_cast::<Simd128BinopOp, { OperationT::<Simd128BinopOp>::OPCODE as u8 }>();
            if !binop.is_null() {
                self.add_op_simd128_binop_op_demand_state(binop, demand);
            } else {
                let shiftop = op.try_cast::<Simd128ShiftOp, { OperationT::<Simd128ShiftOp>::OPCODE as u8 }>();
                if !shiftop.is_null() {
                    self.add_op_simd128_shift_op(shiftop, demand);
                } else {
                    let ternary = op.try_cast::<Simd128TernaryOp, { OperationT::<Simd128TernaryOp>::OPCODE as u8 }>();
                    if !ternary.is_null() {
                        self.add_op_simd128_ternary_op(ternary, demand);
                    } else {
                        let extract_op =
                            op.try_cast::<Simd128ExtractLaneOp, { OperationT::<Simd128ExtractLaneOp>::OPCODE as u8 }>();
                        if !extract_op.is_null() {
                            self.add_op_simd128_extract_lane_op_demand_state(extract_op, demand);
                        } else {
                            let lane_op = op
                                .try_cast::<Simd128LaneMemoryOp, { OperationT::<Simd128LaneMemoryOp>::OPCODE as u8 }>();
                            if !lane_op.is_null() {
                                self.add_op_simd128_lane_memory_op_demand_state(lane_op, demand);
                            } else {
                                let mut shuffle =
                                    op.try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>();
                                if !shuffle.is_null() {
                                    if self.demanded_bytes.size() < Self::MAX_NUM_OPERATIONS as usize {
                                        trace!(
                                            c"Shuffle Op %d, demanded bytes: %#04x\n".p(),
                                            self.input_graph().index(op).id(),
                                            demand.bytes.bytes() as u32
                                        );
                                        self.demanded_bytes
                                            .emplace_back_3::<Ptr<Ptr<Simd128ShuffleOp>>, Ptr<DemandedBytes>, _, _>(
                                                shuffle.p(),
                                                demand.bytes.p(),
                                            );
                                    } else if !self.demanded_limit_reached {
                                        trace!(c"Demanded elements limit reached in RecordOp\n".p());
                                        self.m().demanded_limit_reached = true;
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
        &self,
        op: Ptr<Operation>,
        mut demand: DemandState,
    ) -> optional_3<DemandState> {
        for multi_use in rt::each(self.to_revisit.begin_mut(), self.to_revisit.end_mut()) {
            if multi_use.op() == op {
                (*multi_use).add(demand);
                if multi_use.found_all_users() {
                    // Ensure we don't visit this again from the top-level search.
                    UnorderedSetOperation::insert(&self.visited, Ptr::to(&mut { op }));
                    if V8_FLAGS.trace_wasm_simd_shuffle.to_value() {
                        printf(
                            c"Found all users (%d) of Op %d, demanded bytes: %#04x\n".p(),
                            rt::va!(
                                op.saturated_use_count.get_maybe_saturated() as i32,
                                self.input_graph().index(op).id(),
                                multi_use.demand().bytes.bytes() as u32
                            ),
                        );
                    }
                    return optional_3::from_value(multi_use.demand());
                }
                return optional_3::new();
            }
        }
        if self.to_revisit.size() < Self::MAX_NUM_OPERATIONS as usize {
            self.to_revisit.emplace_back_i32(Ptr::to(&mut { op }), demand.p(), Ptr::to(&mut 1));
        } else if !self.revisit_limit_reached {
            trace!(c"Revisit limit reached\n".p());
            self.m().revisit_limit_reached = true;
        }
        optional_3::new()
    }

    pub unsafe fn try_search_through_pass_thru(
        &self,
        op: Ptr<Operation>,
        demand: Ptr<DemandState>,
        bytes_per_lane: u8,
    ) -> bool {
        if demand.pass_thru_depth >= Self::MAX_PASS_THRU_DEPTH {
            trace!(c"Pass-through depth limit reached at Op %d\n".p(), self.input_graph().index(op).id());
            return false;
        }
        demand.bytes.widen_to_lane_boundary(bytes_per_lane);
        demand.m().pass_thru_depth = demand.pass_thru_depth.wrapping_add(1);
        true
    }

    pub unsafe fn record_partial_op(&self, op: Ptr<Operation>, demand: DemandState) {
        // Don't record it if we can't reduce it.
        if demand.bytes.is_all() {
            return;
        }
        trace!(
            c"Recording partial Op %d, demanded bytes: %#04x\n".p(),
            self.input_graph().index(op).id(),
            demand.bytes.bytes() as u32
        );
        let unop = op.try_cast::<Simd128UnaryOp, { OperationT::<Simd128UnaryOp>::OPCODE as u8 }>();
        if !unop.is_null() {
            self.record_partial_op_simd128_unary_op(unop, demand);
        } else {
            let binop = op.try_cast::<Simd128BinopOp, { OperationT::<Simd128BinopOp>::OPCODE as u8 }>();
            if !binop.is_null() {
                self.record_partial_op_simd128_binop_op(binop, demand);
            } else {
                let shiftop = op.try_cast::<Simd128ShiftOp, { OperationT::<Simd128ShiftOp>::OPCODE as u8 }>();
                if !shiftop.is_null() {
                    self.record_partial_op_simd128_shift_op(shiftop, demand);
                } else {
                    let ternary = op.try_cast::<Simd128TernaryOp, { OperationT::<Simd128TernaryOp>::OPCODE as u8 }>();
                    if !ternary.is_null() {
                        self.record_partial_op_simd128_ternary_op(ternary, demand);
                    } else {
                        let shuffle =
                            op.try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>();
                        if !shuffle.is_null() {
                            trace!(
                                c"Recording partial ShuffleOp %d, demanded lanes: %#04x\n".p(),
                                self.input_graph().index(op).id(),
                                demand.bytes.bytes() as u32
                            );
                            if self.add_user_and_check_found_all(shuffle.cast(), demand).to_bool() {
                                if V8_FLAGS.trace_wasm_simd_shuffle.to_value() {
                                    printf(
                                        c"Found all users (%d) of ShuffleOp %d, demanded lanes: %#04x\n".p(),
                                        rt::va!(
                                            op.saturated_use_count.get_maybe_saturated() as i32,
                                            self.input_graph().index(op).id(),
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

    pub unsafe fn record_partial_op_simd128_unary_op(&self, unop: Ptr<Simd128UnaryOp>, mut demand: DemandState) {
        if Self::is_unary_low_half_op(unop.kind) || Self::is_unary_pass_thru_op(unop.kind) {
            // If we've now visited this unop from all of its users, visit its
            // operand.
            let merged = self.add_user_and_check_found_all(unop.base.base.base.p(), demand);
            if merged.to_bool() {
                demand = *merged.deref_mut_2();
                if Self::is_unary_low_half_op(unop.kind) {
                    demand.bytes.halve_with_limit(element_size_in_bytes(unop.input_element_rep()) as u8);
                } else if !self.try_search_through_pass_thru(
                    unop.base.base.base.p(),
                    demand.p(),
                    element_size_in_bytes(unop.input_element_rep()) as u8,
                ) {
                    return;
                }
                self.add_demand_state(unop.input().base, demand);
            }
        }
    }

    pub unsafe fn record_partial_op_simd128_binop_op(&self, binop: Ptr<Simd128BinopOp>, mut demand: DemandState) {
        if Self::is_binary_low_half_op(binop.kind) || Self::is_binary_pass_thru_op(binop.kind) {
            // If we've now visited this binop from all of its users, visit its
            // operands.
            let merged = self.add_user_and_check_found_all(binop.base.base.base.p(), demand);
            if merged.to_bool() {
                demand = *merged.deref_mut_2();
                if Self::is_binary_low_half_op(binop.kind) {
                    demand.bytes.halve_with_limit(element_size_in_bytes(binop.input_element_rep()) as u8);
                } else if !self.try_search_through_pass_thru(
                    binop.base.base.base.p(),
                    demand.p(),
                    element_size_in_bytes(binop.input_element_rep()) as u8,
                ) {
                    return;
                }
                self.add_demand_state(binop.left().base, demand);
                self.add_demand_state(binop.right().base, demand);
            }
        }
    }

    pub unsafe fn record_partial_op_simd128_ternary_op(&self, ternary: Ptr<Simd128TernaryOp>, mut demand: DemandState) {
        if Self::is_ternary_pass_thru_op(ternary.kind) {
            let merged = self.add_user_and_check_found_all(ternary.base.base.base.p(), demand);
            if merged.to_bool() {
                demand = *merged.deref_mut_2();
                if !self.try_search_through_pass_thru(
                    ternary.base.base.base.p(),
                    demand.p(),
                    element_size_in_bytes(ternary.input_element_rep()) as u8,
                ) {
                    return;
                }
                self.add_demand_state(ternary.first().base, demand);
                self.add_demand_state(ternary.second().base, demand);
                self.add_demand_state(ternary.third().base, demand);
            }
        }
    }

    pub unsafe fn record_partial_op_simd128_shift_op(&self, shiftop: Ptr<Simd128ShiftOp>, mut demand: DemandState) {
        if Self::is_shift_pass_thru_op(shiftop.kind) {
            let merged = self.add_user_and_check_found_all(shiftop.base.base.base.p(), demand);
            if merged.to_bool() {
                demand = *merged.deref_mut_2();
                if !self.try_search_through_pass_thru(
                    shiftop.base.base.base.p(),
                    demand.p(),
                    element_size_in_bytes(shiftop.input_element_rep()) as u8,
                ) {
                    return;
                }
                if V8_FLAGS.trace_wasm_simd_shuffle.to_value() {
                    printf(
                        c"Found all users (%d) of ShiftOp %d, demanded lanes: %#04x\n".p(),
                        rt::va!(
                            shiftop.saturated_use_count.get_maybe_saturated() as i32,
                            self.input_graph().index(shiftop.base.base.base.p()).id(),
                            demand.bytes.bytes() as u32
                        ),
                    );
                }
                self.add_demand_state(shiftop.input().base, demand);
            }
        }
    }

    pub unsafe fn revisit_shuffle(&self, shuffle: Ptr<Simd128ShuffleOp>, mut demanded: DemandedBytes) {
        // The shuffle may have been recorded previously because it had a single user,
        // but that user may have been used by multiple others. Once all those users
        // have been visited, we may now know that fewer bytes are demanded.
        let mut i: u32 = 0;
        while (i as usize) < self.demanded_bytes.size() {
            if self.demanded_bytes.index_mut(i as usize).first == shuffle.base.base.base.p() {
                // DCHECK(demanded.IsLessThanOrEqual(demanded_bytes[i].second));
                self.demanded_bytes.index_mut(i as usize).m().second = demanded;
                return;
            }
            i = i.wrapping_add(1);
        }
        if self.demanded_bytes.size() < Self::MAX_NUM_OPERATIONS as usize {
            self.demanded_bytes.emplace_back_3::<Ptr<Simd128ShuffleOp>, Ptr<DemandedBytes>, Ptr<Simd128ShuffleOp>, _>(
                Ptr::to(&mut { shuffle }),
                demanded.p(),
            );
        } else if !self.demanded_limit_reached {
            trace!(c"Demanded elements limit reached in RevisitShuffle\n".p());
            self.m().demanded_limit_reached = true;
        }
    }

    pub unsafe fn revisit(&self) {
        for multi_user in rt::each(self.to_revisit.begin_mut(), self.to_revisit.end_mut()) {
            if multi_user.found_all_users() {
                let op = multi_user.op();
                let shuffle = op.try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>();
                if !shuffle.is_null() {
                    self.revisit_shuffle(shuffle, multi_user.demand().bytes);
                }
            }
        }
        self.to_revisit.clear();
        self.m().revisit_limit_reached = false;
    }
}

impl WasmShuffleAnalyzerReduction {
    pub unsafe fn search(&self, op: Ptr<Operation>) -> ReductionSearchResult {
        let binop = op.try_cast::<Simd128BinopOp, { OperationT::<Simd128BinopOp>::OPCODE as u8 }>();
        if !binop.is_null() {
            return self.search_simd128_binop_op(binop);
        } else {
            let phi = op.try_cast::<PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>();
            if !phi.is_null() {
                return self.search_phi_op(phi);
            }
        }
        ReductionSearchResult::Continue
    }
}

pub unsafe fn is_top_bottom_interleave(shuffle_op: Ptr<Simd128ShuffleOp>) -> bool {
    if !shuffle_op.is_null() && shuffle_op.left().eq(shuffle_op.right().base) {
        rt::local!(shuffle_bytes, array<u8, 16>);
        copy_n::<_, _, ()>(shuffle_op.shuffle.begin(), SIMD128_SIZE, shuffle_bytes.begin_mut());
        return matches!(SimdShuffle::try_match_canonical(shuffle_bytes), CanonicalShuffle::S16x8TopBottomInterleave);
    }
    false
}

impl WasmShuffleAnalyzerReduction {
    pub unsafe fn search_simd128_binop_op(&self, binop: Ptr<Simd128BinopOp>) -> ReductionSearchResult {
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

        let binop_index = self.input_graph().index(binop.base.base.base.p());
        if !UnorderedSetOpIndexZoneAllocator::insert_copy(&self.visited, binop_index.p()).second {
            return ReductionSearchResult::Continue;
        }
        if !matches!(binop.kind, Simd128BinopOpKind::I32x4Add | Simd128BinopOpKind::I32x4DotI8x16S) {
            return ReductionSearchResult::Continue;
        }
        UnorderedSetOpIndexZoneAllocator::insert_copy(&self.nodes, binop_index.p());
        let left = self.input_graph().get(binop.left().base);
        let right = self.input_graph().get(binop.right().base);
        if matches!(binop.kind, Simd128BinopOpKind::I32x4Add) {
            if matches!(self.search(left), ReductionSearchResult::Abort) {
                return ReductionSearchResult::Abort;
            }
            if matches!(self.search(right), ReductionSearchResult::Abort) {
                return ReductionSearchResult::Abort;
            }
        } else if matches!(binop.kind, Simd128BinopOpKind::I32x4DotI8x16S) {
            if UnorderedSetOpIndexZoneAllocator::contains(&*self.existing_dot_candidates, binop_index.p()) {
                trace!(c"Aborting reduction search at already discovered dot %d\n".p(), binop_index.id());
                self.dot_candidates.clear();
                return ReductionSearchResult::Abort;
            }
            let shuffle_left = left.try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>();
            let shuffle_right = right.try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>();
            if is_top_bottom_interleave(shuffle_left) && is_top_bottom_interleave(shuffle_right) {
                // When we generate I32x4DotI8x16S, we use shuffles to reorder the
                // inputs to preserve the semantics. But now that we've discovered that
                // the result is being horizontally reduced, we know the order of the
                // summation is not important. So, we can remove those shuffles.
                trace!(c"Found a Dot candidate: %d\n".p(), self.input_graph().index(binop.base.base.base.p()).id());
                self.dot_candidates.emplace_back_2::<OpIndex, _, V<Simd128>, _, _>(
                    Ptr::to(&mut self.input_graph().index(binop.base.base.base.p())),
                    Ptr::to(&mut shuffle_left.left()),
                    Ptr::to(&mut shuffle_right.left()),
                );
            }
        }
        ReductionSearchResult::Continue
    }

    pub unsafe fn search_phi_op(&self, phi: Ptr<PhiOp>) -> ReductionSearchResult {
        // We search through phis so we can support an in-loop reduction, and the
        // search supports unrolled loops too.
        let phi_index = self.input_graph().index(phi.base.base.p());
        if !UnorderedSetOpIndexZoneAllocator::insert_copy(&self.visited, phi_index.p()).second {
            return ReductionSearchResult::Continue;
        }
        UnorderedSetOpIndexZoneAllocator::insert_copy(&self.nodes, phi_index.p());
        trace!(c"Found new phi %d\n".p(), phi_index.id());
        let range = phi.inputs_phi_op();
        for input in rt::values(range.begin(), range.end()) {
            if matches!(self.search(self.input_graph().get(input)), ReductionSearchResult::Abort) {
                return ReductionSearchResult::Abort;
            }
        }
        ReductionSearchResult::Continue
    }

    /// Iterate through all the discovered nodes and look at their users, which we
    /// should have discovered them all. The other manual checks are for reduce node
    /// users.
    pub unsafe fn uses_stay_in_reduction(&self, use_map: Ptr<Simd128UseMap>) -> bool {
        let begin = UnorderedSetOpIndexZoneAllocator::begin(&self.nodes);
        let end = UnorderedSetOpIndexZoneAllocator::end(&self.nodes);
        while ne_hash_const_iterator(begin, end) {
            let node = *begin.deref();
            let range = use_map.uses(node);
            for use_ in rt::values(range.begin(), range.end()) {
                if UnorderedSetOpIndexZoneAllocator::contains(&self.nodes, use_.p()) {
                    continue;
                }
                let use_op = self.input_graph().get(use_);
                if use_op.saturated_use_count.is(0) && !use_op.is_required_when_unused() {
                    continue;
                }
                // We allow any other I32x4AddReduce operation that we didn't discover as
                // part of the search.
                let reduce = use_op.try_cast::<Simd128ReduceOp, { OperationT::<Simd128ReduceOp>::OPCODE as u8 }>();
                if !reduce.is_null() {
                    if matches!(reduce.kind, Simd128ReduceOpKind::I32x4AddReduce) {
                        continue;
                    }
                }
                trace!(c"Reduction node %d has outside user %d\n".p(), node.id(), use_.id());
                return false;
            }
            begin.inc();
        }
        true
    }
}

impl WasmShuffleAnalyzer {
    pub unsafe fn run(&self) {
        trace!(c"Running WasmShuffleAnalyzer\n".p());
        let mut processed = self.input_graph().block_count();
        while processed > 0 {
            let block_index = BlockIndex::with_id(processed - 1);
            trace!(c"BLOCK %d\n".p(), block_index.id());
            let block = self.input_graph().get_block_index(block_index);
            let mut idx_range = self.input_graph().operation_indices(block);
            let range = reversed(idx_range.p());
            let begin = range.begin();
            let end = range.end();
            while ne_op_index_iterator(begin, end) {
                let op_idx = begin.deref();
                let op = self.input_graph().get(op_idx);
                self.process(op);
                begin.inc();
            }
            self.demanded_byte_analysis.revisit();
            // TODO(sparker): Reset the state after each block? Currently our testing
            // requires being able to look at demanded_bytes.
            processed -= 1;
        }
    }

    pub unsafe fn process(&self, op: Ptr<Operation>) {
        if should_skip_operation(op) {
            return;
        }
        let unop = op.try_cast::<Simd128UnaryOp, { OperationT::<Simd128UnaryOp>::OPCODE as u8 }>();
        if !unop.is_null() {
            self.process_unary(unop);
            return;
        }
        let binop = op.try_cast::<Simd128BinopOp, { OperationT::<Simd128BinopOp>::OPCODE as u8 }>();
        if !binop.is_null() {
            self.process_binary(binop);
            return;
        }
        let shuffle_op = op.try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>();
        if !shuffle_op.is_null() {
            self.process_shuffle(shuffle_op);
            return;
        }
        let replace_op = op.try_cast::<Simd128ReplaceLaneOp, { OperationT::<Simd128ReplaceLaneOp>::OPCODE as u8 }>();
        if !replace_op.is_null() {
            self.process_replace_lane(replace_op);
            return;
        }
        let extract_op = op.try_cast::<Simd128ExtractLaneOp, { OperationT::<Simd128ExtractLaneOp>::OPCODE as u8 }>();
        if !extract_op.is_null() {
            self.process_extract_lane(extract_op);
            return;
        }
        let lane_op = op.try_cast::<Simd128LaneMemoryOp, { OperationT::<Simd128LaneMemoryOp>::OPCODE as u8 }>();
        if !lane_op.is_null() {
            self.process_lane_memory(lane_op);
            return;
        }
        let reduce_op = op.try_cast::<Simd128ReduceOp, { OperationT::<Simd128ReduceOp>::OPCODE as u8 }>();
        if !reduce_op.is_null() {
            self.process_reduce(reduce_op);
        }
    }

    pub unsafe fn process_unary(&self, unop: Ptr<Simd128UnaryOp>) {
        self.demanded_byte_analysis.add_op(unop, DemandedBytes::all());
    }

    pub unsafe fn process_binary(&self, binop: Ptr<Simd128BinopOp>) {
        self.demanded_byte_analysis.add_op_simd128_binop_op(binop, DemandedBytes::all());
        self.process_narrow_shuffle(binop);
    }

    pub unsafe fn process_replace_lane(&self, replace_op: Ptr<Simd128ReplaceLaneOp>) {
        // FP16 isn't supported.
        if matches!(replace_op.kind, Simd128ReplaceLaneOpKind::F16x8) {
            return;
        }
        let load = self
            .input_graph()
            .get(replace_op.new_lane().base)
            .try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>();
        if !load.is_null() {
            let replace_bytes = element_size_in_bytes(Simd128ReplaceLaneOp::element_rep(replace_op.kind));
            if load.saturated_use_count.is(1)
                && load.loaded_rep.size_in_bytes() as i32 == replace_bytes
                && !load.kind.tagged_base_bit()
                && !load.kind.is_atomic()
            {
                self.add_load_lane_candidate(load, replace_op);
            }
        }
    }

    pub unsafe fn process_extract_lane(&self, extract_op: Ptr<Simd128ExtractLaneOp>) {
        self.demanded_byte_analysis.add_op_simd128_extract_lane_op(extract_op, DemandedBytes::all());
    }

    pub unsafe fn process_lane_memory(&self, lane_op: Ptr<Simd128LaneMemoryOp>) {
        self.demanded_byte_analysis.add_op_simd128_lane_memory_op(lane_op, DemandedBytes::all());
    }

    pub unsafe fn process_reduce(&self, reduce_op: Ptr<Simd128ReduceOp>) {}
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
    shuffle_in: Ptr<Simd128ShuffleOp>,
    shuffle_out: Ptr<Simd128ShuffleOp>,
    shuffle: span<u8>,
    side: ShuffleSide,
    shuffle_in_demanded: DemandedBytes,
) -> optional_3<ShuffleWindows> {
    rt::dcheck!(shuffle_in_demanded.bytes() as i32 <= SIMD128_HALF_SIZE);
    // DCHECK_LE(shuffle.size(), SIMD128_SIZE);
    // DCHECK_EQ(shuffle.data(), &shuffle_out.shuffle[0]);
    let window_size = shuffle_in_demanded.bytes() as usize;
    if window_size > shuffle.size() {
        return optional_3::new();
    }
    let in_range = move |i: u8| self::in_range(i, side);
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
            if all_of(window.begin(), window.end(), in_range)
                && none_of(after.begin(), after.end(), in_range)
                && none_of(before.begin(), before.end(), in_range)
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
                return optional_3::from_value_4(Ptr::to(&mut ShuffleWindows {
                    shuffle_out_window,
                    shuffle_in_window,
                }));
            }
        }
        i = i.wrapping_add(1);
    }
    optional_3::new()
}

impl WasmShuffleAnalyzer {
    /// Return true if shuffle_op will be reduced.
    pub unsafe fn process_shuffle_of_shuffle(
        &self,
        shuffle_in: Ptr<Simd128ShuffleOp>,
        shuffle_out: Ptr<Simd128ShuffleOp>,
        side: ShuffleSide,
    ) -> bool {
        rt::dcheck!(shuffle_in.saturated_use_count.is(1));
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
        if self.is_shuffle_to_shift(shuffle_out) {
            return false;
        }
        let shuffle_out_demanded = self.get_demanded_bytes(shuffle_out.base.base.base.p());
        let shuffle_out_bytes = span::with_first(shuffle_out.shuffle.data(), shuffle_out_demanded.bytes() as usize);
        {
            let mut t = rt::room!([i32; 4]);
            *t.p().cast::<i32>().m() = 8;
            *t.p().cast::<i32>().add(1).m() = 4;
            *t.p().cast::<i32>().add(2).m() = 2;
            *t.p().cast::<i32>().add(3).m() = 1;
            let range = initializer_list::<i32>::of(t.p().raw());
            for at_1 in rt::each(range.begin(), range.end()) {
                let bytes = *at_1 as u8;
                let shuffle_in_demanded = DemandedBytes::low_with_num_bytes(bytes);
                let maybe_windows = get_windows(shuffle_in, shuffle_out, shuffle_out_bytes, side, shuffle_in_demanded);
                if maybe_windows.to_bool_2() {
                    let mut shuffle_out_window = maybe_windows.arrow_mut_2().shuffle_out_window;
                    let mut shuffle_in_window = maybe_windows.arrow_mut_2().shuffle_in_window;
                    trace!(
                        c"Found a window of size %d starting at index %d.\n".p(),
                        shuffle_out_window.output_demanded().bytes() as i32,
                        shuffle_out_window.begin_index() as i32
                    );
                    if V8_FLAGS.trace_wasm_simd_shuffle.to_value() {
                        if V8_FLAGS.trace_wasm_simd_shuffle.to_value() {
                            printf(
                                c"%d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d\n".p(),
                                rt::va!(
                                    *shuffle_out.shuffle.index(0) as i32,
                                    *shuffle_out.shuffle.index(1) as i32,
                                    *shuffle_out.shuffle.index(2) as i32,
                                    *shuffle_out.shuffle.index(3) as i32,
                                    *shuffle_out.shuffle.index(4) as i32,
                                    *shuffle_out.shuffle.index(5) as i32,
                                    *shuffle_out.shuffle.index(6) as i32,
                                    *shuffle_out.shuffle.index(7) as i32,
                                    *shuffle_out.shuffle.index(8) as i32,
                                    *shuffle_out.shuffle.index(9) as i32,
                                    *shuffle_out.shuffle.index(10) as i32,
                                    *shuffle_out.shuffle.index(11) as i32,
                                    *shuffle_out.shuffle.index(12) as i32,
                                    *shuffle_out.shuffle.index(13) as i32,
                                    *shuffle_out.shuffle.index(14) as i32,
                                    *shuffle_out.shuffle.index(15) as i32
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
                        c"Incoming ShuffleOp can be reduced to %d bytes, from byte %d\n".p(),
                        shuffle_in_window.output_demanded().bytes() as i32,
                        shuffle_in_window.begin_index() as i32
                    );
                    if shuffle_out_window.input_requires_shift() {
                        // shuffle_in needs to write the selected shuffle_in_demanded_bytes of
                        // bytes into its LSBs.
                        self.shuffles_to_shift.emplace_back(shuffle_in_window.p());
                        // shuffle_out.shuffle will need to be updated to read the modified
                        // shuffle_in.
                        self.shuffles_to_read_shifted.emplace_back(shuffle_out_window.p());
                    }
                    // shuffle_in will be reduced.
                    self.demanded_byte_analysis
                        .record_op(shuffle_in.base.base.base.p(), shuffle_in_window.output_demanded());
                    return true;
                }
            }
        }
        false
    }

    pub unsafe fn could_load_pair(&self, load0: Ptr<LoadOp>, load1: Ptr<LoadOp>) -> bool {
        rt::dcheck!(!OperationT::<LoadOp>::eq(&*load0, load1.cast()));
        // Before adding a candidate, ensure that the loads can be scheduled together
        // and that the accesses are consecutive.
        if !load0.kind.eq(load1.kind) {
            return false;
        }
        // Only try this for loads in the same block.
        if self
            .input_graph()
            .block_index_of_operation(load0.base.base.p())
            .ne(self.input_graph().block_index_of_operation(load1.base.base.p()))
        {
            return false;
        }
        if load0.base().ne(load1.base()) {
            return false;
        }
        if ne(load0.index(), load1.index()) {
            return false;
        }
        // TODO(sparker): Can we use absolute diff..? I guess this would require
        // some permutation after the load.
        if load1.offset.wrapping_sub(load0.offset) != SIMD128_SIZE {
            return false;
        }
        // Calculate whether second can be moved next to first by comparing the
        // effects through the sequence of operations in between.
        let can_reschedule = move |first_idx: OpIndex, second_idx: OpIndex| -> bool {
            let second = self.input_graph().get(second_idx);
            let second_effects = second.effects();
            let mut prev_idx = self.input_graph().previous_index(second_idx);
            let second_is_trapping_load = second.is_trapping_load();
            while prev_idx.ne(first_idx) {
                let prev_op = self.input_graph().get(prev_idx);
                let prev_effects = prev_op.effects();
                let both_protected = second_is_trapping_load && prev_op.is_trapping_load();
                if both_protected && cannot_swap_trapping_loads(prev_effects, second_effects) {
                    return false;
                } else if cannot_swap_operations(prev_effects, second_effects) {
                    return false;
                }
                prev_idx = self.input_graph().previous_index(prev_idx);
            }
            true
        };
        let mut first_idx = self.input_graph().index(load0.base.base.p());
        let mut second_idx = self.input_graph().index(load1.base.base.p());
        if first_idx.offset() > second_idx.offset() {
            swap_mut(first_idx.p(), second_idx.p());
        }
        can_reschedule(first_idx, second_idx)
    }

    pub unsafe fn add_load_multiple_candidate(
        &self,
        even_shuffle: Ptr<Simd128ShuffleOp>,
        odd_shuffle: Ptr<Simd128ShuffleOp>,
        left: Ptr<LoadOp>,
        right: Ptr<LoadOp>,
        mut kind: Simd128LoadPairDeinterleaveOpKind,
    ) {
        rt::dcheck!(!OperationT::<Simd128ShuffleOp>::eq(&*even_shuffle, odd_shuffle.base.base.p()));
        if self.could_load_pair(left, right) {
            self.deinterleave_load_candidates.emplace_back_load_op(kind.p(), left, right, even_shuffle, odd_shuffle);
        }
    }

    pub unsafe fn process_shuffle_of_loads(
        &self,
        shuffle: Ptr<Simd128ShuffleOp>,
        left: Ptr<LoadOp>,
        right: Ptr<LoadOp>,
    ) {
        rt::dcheck!(shuffle.left().base.eq(self.input_graph().index(left.base.base.p())));
        rt::dcheck!(shuffle.right().base.eq(self.input_graph().index(right.base.base.p())));
        // We're looking for two shuffle users of these two loads, so ensure the
        // number of users doesn't exceed two.
        if !left.saturated_use_count.is(2) || !right.saturated_use_count.is(2) {
            return;
        }
        // Look for even and odd shuffles. If we find one, then also check if we've
        // already found another shuffle, performing the opposite action, on the same
        // two loads. And if this is true, then we add a candidate including both
        // shuffles and both loads.
        let add_shuffle = move |shuffles: Ptr<SmallZoneVector<Ptr<Simd128ShuffleOp>, 8>>,
                                other_shuffles: Ptr<SmallZoneVector<Ptr<Simd128ShuffleOp>, 8>>,
                                is_even: bool,
                                kind: Simd128LoadPairDeinterleaveOpKind| {
            shuffles.push_back(shuffle);
            let other_shuffle = self.get_other_shuffle_user(left, right, other_shuffles);
            if other_shuffle.to_bool() {
                if is_even {
                    self.add_load_multiple_candidate(shuffle, *other_shuffle.value_mut(), left, right, kind);
                } else {
                    self.add_load_multiple_candidate(*other_shuffle.value_mut(), shuffle, left, right, kind);
                }
            }
        };
        if self.get_demanded_bytes(shuffle.base.base.base.p()).is_all() {
            // Full width shuffles.
            rt::local!(shuffle_bytes, array<u8, 16>);
            copy_n::<_, _, ()>(shuffle.shuffle.begin(), SIMD128_SIZE, shuffle_bytes.begin_mut());
            let canonical = SimdShuffle::try_match_canonical(shuffle_bytes);
            match canonical {
                CanonicalShuffle::S64x2Even => {
                    add_shuffle(
                        self.even_64x2_shuffles.p(),
                        self.odd_64x2_shuffles.p(),
                        true,
                        Simd128LoadPairDeinterleaveOpKind::_64x4,
                    );
                }
                CanonicalShuffle::S64x2Odd => {
                    add_shuffle(
                        self.odd_64x2_shuffles.p(),
                        self.even_64x2_shuffles.p(),
                        false,
                        Simd128LoadPairDeinterleaveOpKind::_64x4,
                    );
                }
                CanonicalShuffle::S32x4Even => {
                    add_shuffle(
                        self.even_32x4_shuffles.p(),
                        self.odd_32x4_shuffles.p(),
                        true,
                        Simd128LoadPairDeinterleaveOpKind::_32x8,
                    );
                }
                CanonicalShuffle::S32x4Odd => {
                    add_shuffle(
                        self.odd_32x4_shuffles.p(),
                        self.even_32x4_shuffles.p(),
                        false,
                        Simd128LoadPairDeinterleaveOpKind::_32x8,
                    );
                }
                CanonicalShuffle::S16x8Even => {
                    add_shuffle(
                        self.even_16x8_shuffles.p(),
                        self.odd_16x8_shuffles.p(),
                        true,
                        Simd128LoadPairDeinterleaveOpKind::_16x16,
                    );
                }
                CanonicalShuffle::S16x8Odd => {
                    add_shuffle(
                        self.odd_16x8_shuffles.p(),
                        self.even_16x8_shuffles.p(),
                        false,
                        Simd128LoadPairDeinterleaveOpKind::_16x16,
                    );
                }
                CanonicalShuffle::S8x16Even => {
                    add_shuffle(
                        self.even_8x16_shuffles.p(),
                        self.odd_8x16_shuffles.p(),
                        true,
                        Simd128LoadPairDeinterleaveOpKind::_8x32,
                    );
                }
                CanonicalShuffle::S8x16Odd => {
                    add_shuffle(
                        self.odd_8x16_shuffles.p(),
                        self.even_8x16_shuffles.p(),
                        false,
                        Simd128LoadPairDeinterleaveOpKind::_8x32,
                    );
                }
                _ => {}
            }
        }
    }

    /// If 'input' is only used by 'shuffle' we may be able to reduce input
    /// based upon the most-significant byte used by shuffle.
    pub unsafe fn try_reduce_from_msb(&self, input: OpIndex, shuffle: Ptr<Simd128ShuffleOp>, side: ShuffleSide) {
        let shift_window = self.find_shift_window(shuffle);
        let start_index = if !shift_window.is_null() { shift_window.begin_index() as i32 } else { 0i32 } as u8;
        let count: u8 = if !shift_window.is_null() {
            shift_window.output_demanded().bytes()
        } else {
            self.get_demanded_bytes(shuffle.base.base.base.p()).bytes()
        };
        let mut max = optional_2::<u8>::new();
        for i in 0..count as u32 {
            let index = *shuffle.shuffle.index((start_index as u32 + i) as usize);
            if in_range(index, side) {
                max =
                    optional_2::from_value_2(((index as i32 % SIMD128_SIZE) as u8).max(max.value_or(Ptr::to(&mut 0))));
            }
        }
        if max.to_bool() {
            // input can be reduced.
            trace!(c"Can reduce Op %d based upon max used index: %d\n".p(), input.id(), *max.value_mut() as i32);
            self.demanded_byte_analysis.add(input, DemandedBytes::low_from_max_shuffle_index(*max.value_mut()));
        }
    }

    pub unsafe fn process_shuffle(&self, shuffle: Ptr<Simd128ShuffleOp>) {
        let mut reduced_left = false;
        let mut reduced_right = false;
        let left = self.input_graph().get(shuffle.left().base);
        let right = self.input_graph().get(shuffle.right().base);
        if !matches!(shuffle.kind, Simd128ShuffleOpKind::I8x16) {
            return;
        }
        // Experimental flags controls the generation of deinterleaving loads.
        if FlagValues::WASM_DEINTERLEAVE_LOADS.to_value() {
            let load_left = left.try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>();
            let load_right = right.try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>();
            // TODO(sparker): Handle I8x8 shuffles, which will likely mean that the
            // input to the shuffles are Simd128LoadTransformOp::Load64Zero.
            if !load_left.is_null() && !load_right.is_null() {
                self.process_shuffle_of_loads(shuffle, load_left, load_right);
                return;
            }
        }
        // Experimental flags controls reducing shuffles depending on specific bit
        // patterns.
        if FlagValues::FUTURE_WASM_SIMD_OPT.to_value() {
            let shuffle_left = left.try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>();
            let shuffle_right = right.try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>();
            if !shuffle_left.is_null()
                && matches!(shuffle_left.kind, Simd128ShuffleOpKind::I8x16)
                && shuffle_left.saturated_use_count.is(1)
            {
                reduced_left = self.process_shuffle_of_shuffle(shuffle_left, shuffle, ShuffleSide::Left);
            }
            if !shuffle_right.is_null()
                && matches!(shuffle_right.kind, Simd128ShuffleOpKind::I8x16)
                && shuffle_right.saturated_use_count.is(1)
            {
                reduced_right = self.process_shuffle_of_shuffle(shuffle_right, shuffle, ShuffleSide::Right);
            }
        }
        let max_uses = if shuffle.left().eq(shuffle.right().base) { 2i32 } else { 1i32 } as u8;
        if !reduced_left && left.saturated_use_count.is(max_uses as i32) {
            self.try_reduce_from_msb(shuffle.left().base, shuffle, ShuffleSide::Left);
        }
        if !reduced_right && right.saturated_use_count.is(max_uses as i32) {
            self.try_reduce_from_msb(shuffle.right().base, shuffle, ShuffleSide::Right);
        }
    }
}

pub unsafe fn get_narrow_shuffle_mask_1(
    lower_lanes: Ptr<array<u8, 8>>,
    upper_lanes: Ptr<array<u8, 8>>,
) -> array<u8, 16> {
    let mut replacement_mask = array::<u8, 16> { __elems: [0; 16] };
    let write_mask_half = {
        let replacement_mask = replacement_mask.p();
        move |lanes: Ptr<array<u8, 8>>, output_byte_offset: i32| {
            // Number of lanes after both inputs' lowest eight bytes were widened.
            let lanes_per_input = SIMD128_HALF_SIZE / 1;
            for output_lane in 0..lanes_per_input {
                let source_lane = *lanes.index(output_lane as usize);
                // Second widened vector's indices start after the first's indices.
                let source_offset = if (source_lane as i32) < lanes_per_input {
                    source_lane as i32
                } else {
                    SIMD128_SIZE.wrapping_add(source_lane as i32 - lanes_per_input)
                } as u8;
                let replacement_byte_offset = output_byte_offset.wrapping_add(output_lane);
                // Select each byte of the original lane.
                for byte in 0..1i32 {
                    *replacement_mask.index_mut(replacement_byte_offset.wrapping_add(byte) as usize).m() =
                        source_offset.wrapping_add(byte as u8);
                }
            }
        }
    };
    write_mask_half(lower_lanes, 0);
    write_mask_half(upper_lanes, SIMD128_HALF_SIZE);
    replacement_mask
}

pub unsafe fn get_narrow_shuffle_mask_2(
    lower_lanes: Ptr<array<u8, 8>>,
    upper_lanes: Ptr<array<u8, 8>>,
) -> array<u8, 16> {
    let mut replacement_mask = array::<u8, 16> { __elems: [0; 16] };
    let write_mask_half = {
        let replacement_mask = replacement_mask.p();
        move |lanes: Ptr<array<u8, 8>>, output_byte_offset: i32| {
            // Number of lanes after both inputs' lowest eight bytes were widened.
            let lanes_per_input = SIMD128_HALF_SIZE / 2;
            for output_lane in 0..lanes_per_input {
                let source_lane = *lanes.index(output_lane as usize);
                // Second widened vector's indices start after the first's indices.
                let source_offset = if (source_lane as i32) < lanes_per_input {
                    (source_lane as i32).wrapping_mul(2)
                } else {
                    SIMD128_SIZE.wrapping_add((source_lane as i32 - lanes_per_input).wrapping_mul(2))
                } as u8;
                let replacement_byte_offset = output_byte_offset.wrapping_add(output_lane.wrapping_mul(2));
                // Select each byte of the original lane.
                for byte in 0..2i32 {
                    *replacement_mask.index_mut(replacement_byte_offset.wrapping_add(byte) as usize).m() =
                        source_offset.wrapping_add(byte as u8);
                }
            }
        }
    };
    write_mask_half(lower_lanes, 0);
    write_mask_half(upper_lanes, SIMD128_HALF_SIZE);
    replacement_mask
}

impl WasmShuffleAnalyzer {
    /// Reduce low-half widens, lower/upper-half shuffles and narrowing with the
    /// same signedness into one shuffle of the byte or half-word inputs.
    pub unsafe fn process_narrow_shuffle(&self, binop: Ptr<Simd128BinopOp>) {
        let mut low_widen_kind = Simd128UnaryOpKind::S128Not;
        match binop.kind {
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
        let graph = self.input_graph();
        let lower = graph
            .get(binop.left().base)
            .try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>();
        let upper = graph
            .get(binop.right().base)
            .try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>();
        if lower.is_null()
            || upper.is_null()
            || !matches!(lower.kind, Simd128ShuffleOpKind::I8x16)
            || !matches!(upper.kind, Simd128ShuffleOpKind::I8x16)
            || lower.left().ne(upper.left().base)
            || lower.right().ne(upper.right().base)
        {
            return;
        }
        let ext1 =
            graph.get(lower.left().base).try_cast::<Simd128UnaryOp, { OperationT::<Simd128UnaryOp>::OPCODE as u8 }>();
        let ext2 =
            graph.get(lower.right().base).try_cast::<Simd128UnaryOp, { OperationT::<Simd128UnaryOp>::OPCODE as u8 }>();
        // Check the low-half widens' width and signedness matches the narrowing op.
        if ext1.is_null() || ext2.is_null() || ext1.kind != low_widen_kind || ext2.kind != low_widen_kind {
            return;
        }
        let lower_indices = lower.shuffle.data();
        let upper_indices = upper.shuffle.data();
        let lower_mask = array::<u8, 8> { __elems: [0; 8] };
        let upper_mask = array::<u8, 8> { __elems: [0; 8] };
        let replacement_mask: array<u8, 16> = if matches!(
            low_widen_kind,
            Simd128UnaryOpKind::I16x8SConvertI8x16Low | Simd128UnaryOpKind::I16x8UConvertI8x16Low
        ) {
            if !SimdShuffle::try_match16x8_shuffle(lower_indices, lower_mask.data_mut())
                || !SimdShuffle::try_match16x8_shuffle(upper_indices, upper_mask.data_mut())
            {
                return;
            }
            get_narrow_shuffle_mask_1(lower_mask.p(), upper_mask.p())
        } else {
            if !SimdShuffle::try_match32x4_shuffle(lower_indices, lower_mask.data_mut())
                || !SimdShuffle::try_match32x4_shuffle(upper_indices, upper_mask.data_mut())
            {
                return;
            }
            get_narrow_shuffle_mask_2(lower_mask.p(), upper_mask.p())
        };
        self.narrow_shuffle_candidates.push_back(NarrowShuffleCandidate {
            narrow: self.input_graph().index(binop.base.base.base.p()),
            left: ext1.input().base,
            right: ext2.input().base,
            shuffle: replacement_mask,
        });
    }
}
