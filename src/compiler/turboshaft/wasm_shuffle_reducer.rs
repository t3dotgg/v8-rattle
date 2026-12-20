// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-shuffle-reducer.cc, src/compiler/turboshaft/wasm-shuffle-reducer.h

use crate::lib::__algorithm::max_element::max_element_const_u8_ptr;
use crate::lib::__bit::bit_ceil::bit_ceil_u8;
use crate::lib::__fwd::span::dynamic_extent;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{
    SmallVector_DeinterleaveLoadCandidate_8, SmallVector_DeinterleaveLoadShuffle_8, SmallVector_DeinterleaveLoad_8,
    SmallVector_DotCandidate_2, SmallVector_DotCandidate_4, SmallVector_NarrowShuffleCandidate_4,
    SmallVector_ShuffleWindow_8_c37c, SmallVector_ab9d,
};
use crate::src::codegen::machine_type::ElementSizeInBytes;
use crate::src::common::globals::{kSimd128HalfSize, kSimd128Size};
use crate::src::compiler::backend::simd_shuffle::{SimdShuffle, simd_shuffle_canonical_shuffle};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_e891, Assembler_GraphVisitor_WasmShuffleReducer, EmitProjectionReducer_44f1,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor_1be8;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{BlockIndex, ConstOrV_Word64_usize, OpIndex, V_Simd128, V_Word64, op_ne};
use crate::src::compiler::turboshaft::operations::{
    CannotSwapOperations, CannotSwapTrappingLoads, LoadOp, Operation, OperationT_PhiOp, PhiOp, ShouldSkipOperation,
    Simd128BinopOp, Simd128BinopOp_Kind, Simd128ExtractLaneOp, Simd128LaneMemoryOp, Simd128LoadPairDeinterleaveOp_Kind,
    Simd128ReduceOp, Simd128ReplaceLaneOp, Simd128ShiftOp, Simd128ShiftOp_Kind, Simd128ShuffleOp,
    Simd128ShuffleOp_Kind, Simd128TernaryOp, Simd128TernaryOp_Kind, Simd128UnaryOp, Simd128UnaryOp_Kind,
    simd128_binop_op_kind, simd128_extract_lane_op_kind, simd128_lane_memory_op_mode,
    simd128_load_pair_deinterleave_op_kind, simd128_reduce_op_kind, simd128_replace_lane_op_kind,
    simd128_shuffle_op_kind, simd128_unary_op_kind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_c9da;
use crate::src::compiler::turboshaft::use_map::{Simd128UseMap, UseMap};
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::copies::base::iterator::{
    Reversed_iterator_range_OpIndexIterator, iterator_range_reverse_iterator_OpIndexIterator,
};
use crate::src::copies::lib::__algorithm::all_of::__Cr_all_of___wrap_iter_const_u8_ptr_Lambda___wrap_iter_const_u8_ptr___wrap_iter_const_u8_p_f3aed;
use crate::src::copies::lib::__algorithm::copy::copy_c2e0;
use crate::src::copies::lib::__algorithm::copy_n::{copy_n_4986, copy_n_aa3b};
use crate::src::copies::lib::__algorithm::find::{
    __Cr_find___wrap_iter_const_Kind_ptr_Kind___wrap_iter_const_Kind_ptr___wrap_iter_const_Ki_15089,
    __Cr_find___wrap_iter_const_Kind_ptr_Kind___wrap_iter_const_Kind_ptr___wrap_iter_const_Ki_347b5,
};
use crate::src::copies::lib::__algorithm::min_element::min_element_const_u8_ptr;
use crate::src::copies::lib::__algorithm::none_of::none_of___wrap_iter_const_u8_ptr_Lambda;
use crate::src::copies::lib::__algorithm::transform::transform_const_u8_ptr_73bb;
use crate::src::copies::lib::__hash_table::{
    __hash_const_iterator___hash_node_OpIndex_void_ptr_ptr,
    op_ne___hash_const_iterator___hash_node_OpIndex_void_ptr_ptr_ref,
};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    op_ne_OpIndexIterator_OpIndexIterator, reverse_iterator_OpIndexIterator,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr_op_eq___wrap_iter_const_Kind_ptr_ref___wrap_iter_cons_1f363,
    __Cr_op_eq___wrap_iter_const_Kind_ptr_ref___wrap_iter_cons_6ab71,
};
use crate::src::copies::lib::__optional::optional::{
    optional_DemandState, optional_DotCandidate, optional_NarrowShuffleCandidate, optional_OpIndex,
    optional_ShuffleWindows, optional_const_Simd128ReplaceLaneOp_ptr, optional_const_Simd128ShuffleOp_ptr, optional_u8,
};
use crate::src::copies::lib::__utility::pair::{get_0_f075, get_1_ad7f, pair_e1c0};
use crate::src::copies::lib::__utility::swap::swap_OpIndex;
use crate::src::copies::lib::array::{array_Kind_10, array_Kind_6, array_u8_16, array_u8_8};
use crate::src::copies::lib::initializer_list::initializer_list_i32;
use crate::src::copies::lib::span::span_const_u8;
use crate::src::copies::lib::unordered_map::{
    op_eq___hash_map_iterator_3ef5_ref, op_eq___hash_map_iterator_4f70_ref, unordered_map_ab8d,
    unordered_map_const_LoadOp_ptr_bb07,
};
use crate::src::copies::lib::unordered_set::{unordered_set_2766, unordered_set_OpIndex_1ff8};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    SmallZoneVector_ShuffleWindow_8, SmallZoneVector_const_Simd128ShuffleOp_ptr_8, ZoneUnorderedMap_909e,
    ZoneUnorderedMap_const_LoadOp_ptr_f9fd, ZoneUnorderedSet_OpIndex, ZoneUnorderedSet_const_Operation_ptr,
    ZoneVector_37e7, ZoneVector_MultiUserBits,
};

impl DemandedByteAnalysis {
    pub unsafe fn Add(this: *mut Self, node: OpIndex, demand: DemandedByteAnalysis_DemandState) {
        let op: *const Operation = Graph::Get_const(Self::input_graph(this), node);
        // We're trying to find out which SIMD bytes of op are used. If op has more
        // than a single user we will have to visit it multiple times. Both `Record`
        // methods will attempt to recursively add more operations.
        if (*op).saturated_use_count.Is(1) {
            Self::RecordOp(this, op, demand);
        } else {
            Self::RecordPartialOp(this, op, demand);
        }
    }

    pub unsafe fn AddOp_Simd128UnaryOp_ref_DemandState(
        this: *mut Self,
        unop: *const Simd128UnaryOp,
        mut demand: DemandedByteAnalysis_DemandState,
    ) {
        if Self::Visited(this, &raw const (*unop).base.base.base) {
            return;
        }
        unordered_set_2766::insert(&raw mut (*this).visited_.base, &mut &raw const (*unop).base.base.base);
        if Self::IsUnaryLowHalfOp((*unop).kind) {
            DemandedBytes::HalveWithLimit(
                &raw mut demand.bytes,
                ElementSizeInBytes(Simd128UnaryOp::input_element_rep(unop)) as u8,
            );
            Self::Add(this, Simd128UnaryOp::input(unop).base, demand);
        } else if Self::IsUnaryPassThruOp((*unop).kind) {
            if !Self::TrySearchThroughPassThru(
                this,
                &raw const (*unop).base.base.base,
                &raw mut demand,
                ElementSizeInBytes(Simd128UnaryOp::input_element_rep(unop)) as u8,
            ) {
                return;
            }
            Self::Add(this, Simd128UnaryOp::input(unop).base, demand);
        }
    }

    pub unsafe fn AddOp(this: *mut Self, binop: *const Simd128BinopOp, mut demand: DemandedByteAnalysis_DemandState) {
        if Self::Visited(this, &raw const (*binop).base.base.base) {
            return;
        }
        unordered_set_2766::insert(&raw mut (*this).visited_.base, &mut &raw const (*binop).base.base.base);
        if Self::IsBinaryLowHalfOp((*binop).kind) {
            DemandedBytes::HalveWithLimit(
                &raw mut demand.bytes,
                ElementSizeInBytes(Simd128BinopOp::input_element_rep_const(binop)) as u8,
            );
            Self::Add(this, Simd128BinopOp::left(binop).base, demand);
            Self::Add(this, Simd128BinopOp::right(binop).base, demand);
        } else if Self::IsBinaryPassThruOp((*binop).kind) {
            if !Self::TrySearchThroughPassThru(
                this,
                &raw const (*binop).base.base.base,
                &raw mut demand,
                ElementSizeInBytes(Simd128BinopOp::input_element_rep_const(binop)) as u8,
            ) {
                return;
            }
            Self::Add(this, Simd128BinopOp::left(binop).base, demand);
            Self::Add(this, Simd128BinopOp::right(binop).base, demand);
        }
    }

    pub unsafe fn AddOp_Simd128ExtractLaneOp_ref_DemandState(
        this: *mut Self,
        extract_op: *const Simd128ExtractLaneOp,
        mut demand: DemandedByteAnalysis_DemandState,
    ) {
        if Self::Visited(this, &raw const (*extract_op).base.base.base) {
            return;
        }
        unordered_set_2766::insert(&raw mut (*this).visited_.base, &mut &raw const (*extract_op).base.base.base);
        // F16 isn't supported yet because the element rep is Float32.
        if (*extract_op).kind == simd128_extract_lane_op_kind::kF16x8 {
            return;
        }
        let elem_size = ElementSizeInBytes(Simd128ExtractLaneOp::element_rep((*extract_op).kind)) as u8;
        demand.bytes = DemandedBytes::LowFromLane(elem_size, (*extract_op).lane);
        if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
            PrintF(
                c"ExtractOp %d extracts lane %d, of size %d, so demands: %#04x\n".as_ptr(),
                rt::va!(
                    Graph::Index(Self::input_graph(this), &raw const (*extract_op).base.base.base).id(),
                    (*extract_op).lane as i32,
                    elem_size as i32,
                    demand.bytes.bytes() as u32
                ),
            );
        }
        Self::Add(this, Simd128ExtractLaneOp::input(extract_op).base, demand);
    }

    pub unsafe fn AddOp_Simd128LaneMemoryOp_ref_DemandState(
        this: *mut Self,
        lane_op: *const Simd128LaneMemoryOp,
        mut demand: DemandedByteAnalysis_DemandState,
    ) {
        if Self::Visited(this, &raw const (*lane_op).base.base.base) {
            return;
        }
        unordered_set_2766::insert(&raw mut (*this).visited_.base, &mut &raw const (*lane_op).base.base.base);
        if (*lane_op).mode == simd128_lane_memory_op_mode::kStore {
            demand.bytes = DemandedBytes::LowFromLane(Simd128LaneMemoryOp::lane_size(lane_op), (*lane_op).lane);
            if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                PrintF(
                    c"LaneMemoryOp %d stores lane %d, of size %d, so demands: %#04x\n".as_ptr(),
                    rt::va!(
                        Graph::Index(Self::input_graph(this), &raw const (*lane_op).base.base.base).id(),
                        (*lane_op).lane as i32,
                        Simd128LaneMemoryOp::lane_size(lane_op) as i32,
                        demand.bytes.bytes() as u32
                    ),
                );
            }
            Self::Add(this, Simd128LaneMemoryOp::value(lane_op), demand);
        }
    }

    pub unsafe fn AddOp_Simd128ShiftOp_ref(
        this: *mut Self,
        shiftop: *const Simd128ShiftOp,
        mut demand: DemandedByteAnalysis_DemandState,
    ) {
        if Self::Visited(this, &raw const (*shiftop).base.base.base) {
            return;
        }
        unordered_set_2766::insert(&raw mut (*this).visited_.base, &mut &raw const (*shiftop).base.base.base);
        if Self::IsShiftPassThruOp((*shiftop).kind) {
            if !Self::TrySearchThroughPassThru(
                this,
                &raw const (*shiftop).base.base.base,
                &raw mut demand,
                ElementSizeInBytes(Simd128ShiftOp::input_element_rep(shiftop)) as u8,
            ) {
                return;
            }
            Self::Add(this, Simd128ShiftOp::input(shiftop).base, demand);
        }
    }

    pub unsafe fn AddOp_Simd128TernaryOp_ref(
        this: *mut Self,
        ternary: *const Simd128TernaryOp,
        mut demand: DemandedByteAnalysis_DemandState,
    ) {
        if Self::Visited(this, &raw const (*ternary).base.base.base) {
            return;
        }
        unordered_set_2766::insert(&raw mut (*this).visited_.base, &mut &raw const (*ternary).base.base.base);
        if Self::IsTernaryPassThruOp((*ternary).kind) {
            if !Self::TrySearchThroughPassThru(
                this,
                &raw const (*ternary).base.base.base,
                &raw mut demand,
                ElementSizeInBytes(Simd128TernaryOp::input_element_rep(ternary)) as u8,
            ) {
                return;
            }
            Self::Add(this, Simd128TernaryOp::first(ternary).base, demand);
            Self::Add(this, Simd128TernaryOp::second(ternary).base, demand);
            Self::Add(this, Simd128TernaryOp::third(ternary).base, demand);
        }
    }

    pub unsafe fn RecordOp(this: *mut Self, op: *const Operation, mut demand: DemandedByteAnalysis_DemandState) {
        // Don't record it if we can't reduce it.
        if demand.bytes.IsAll() {
            return;
        }
        let unop = Operation::TryCast_Simd128UnaryOp(op);
        if !unop.is_null() {
            Self::AddOp_Simd128UnaryOp_ref_DemandState(this, unop, demand);
        } else {
            let binop = Operation::TryCast_Simd128BinopOp(op);
            if !binop.is_null() {
                Self::AddOp(this, binop, demand);
            } else {
                let shiftop = Operation::TryCast_Simd128ShiftOp(op);
                if !shiftop.is_null() {
                    Self::AddOp_Simd128ShiftOp_ref(this, shiftop, demand);
                } else {
                    let ternary = Operation::TryCast_Simd128TernaryOp(op);
                    if !ternary.is_null() {
                        Self::AddOp_Simd128TernaryOp_ref(this, ternary, demand);
                    } else {
                        let extract_op = Operation::TryCast_Simd128ExtractLaneOp_const(op);
                        if !extract_op.is_null() {
                            Self::AddOp_Simd128ExtractLaneOp_ref_DemandState(this, extract_op, demand);
                        } else {
                            let lane_op = Operation::TryCast_Simd128LaneMemoryOp(op);
                            if !lane_op.is_null() {
                                Self::AddOp_Simd128LaneMemoryOp_ref_DemandState(this, lane_op, demand);
                            } else {
                                let mut shuffle = Operation::TryCast_Simd128ShuffleOp(op);
                                if !shuffle.is_null() {
                                    if ZoneVector_37e7::size(&raw const (*this).demanded_bytes_)
                                        < Self::kMaxNumOperations as usize
                                    {
                                        if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                                            PrintF(
                                                c"Shuffle Op %d, demanded bytes: %#04x\n".as_ptr(),
                                                rt::va!(
                                                    Graph::Index(Self::input_graph(this), op).id(),
                                                    demand.bytes.bytes() as u32
                                                ),
                                            );
                                        }
                                        ZoneVector_37e7::emplace_back_325b(
                                            &raw mut (*this).demanded_bytes_,
                                            &raw mut shuffle,
                                            &raw mut demand.bytes,
                                        );
                                    } else if !(*this).demanded_limit_reached_ {
                                        if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                                            PrintF(
                                                c"Demanded elements limit reached in RecordOp\n".as_ptr(),
                                                rt::va!(),
                                            );
                                        }
                                        (*this).demanded_limit_reached_ = true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pub unsafe fn AddUserAndCheckFoundAll(
        this: *mut Self,
        op: *const Operation,
        mut demand: DemandedByteAnalysis_DemandState,
    ) -> optional_DemandState {
        for multi_use in rt::each(
            ZoneVector_MultiUserBits::begin(&raw mut (*this).to_revisit_),
            ZoneVector_MultiUserBits::end(&raw mut (*this).to_revisit_),
        ) {
            if (*multi_use).op() == op {
                DemandedByteAnalysis_MultiUserBits::Add(multi_use, demand);
                if (*multi_use).FoundAllUsers() {
                    // Ensure we don't visit this again from the top-level search.
                    unordered_set_2766::insert(&raw mut (*this).visited_.base, &mut { op });
                    if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                        PrintF(
                            c"Found all users (%d) of Op %d, demanded bytes: %#04x\n".as_ptr(),
                            rt::va!(
                                (*op).saturated_use_count.GetMaybeSaturated() as i32,
                                Graph::Index(Self::input_graph(this), op).id(),
                                (*multi_use).demand().bytes.bytes() as u32
                            ),
                        );
                    }
                    return optional_DemandState::new_DemandState_0((*multi_use).demand());
                }
                return optional_DemandState::new();
            }
        }
        if ZoneVector_MultiUserBits::size(&raw const (*this).to_revisit_) < Self::kMaxNumOperations as usize {
            ZoneVector_MultiUserBits::emplace_back_02c3(
                &raw mut (*this).to_revisit_,
                &mut { op },
                &raw mut demand,
                &mut 1,
            );
        } else if !(*this).revisit_limit_reached_ {
            if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                PrintF(c"Revisit limit reached\n".as_ptr(), rt::va!());
            }
            (*this).revisit_limit_reached_ = true;
        }
        optional_DemandState::new()
    }

    pub unsafe fn TrySearchThroughPassThru(
        this: *const Self,
        op: *const Operation,
        demand: *mut DemandedByteAnalysis_DemandState,
        bytes_per_lane: u8,
    ) -> bool {
        if (*demand).pass_thru_depth >= Self::kMaxPassThruDepth {
            if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                PrintF(
                    c"Pass-through depth limit reached at Op %d\n".as_ptr(),
                    rt::va!(Graph::Index(Self::input_graph(this), op).id()),
                );
            }
            return false;
        }
        DemandedBytes::WidenToLaneBoundary(&raw mut (*demand).bytes, bytes_per_lane);
        (*demand).pass_thru_depth = (*demand).pass_thru_depth.wrapping_add(1);
        true
    }

    pub unsafe fn RecordPartialOp(this: *mut Self, op: *const Operation, demand: DemandedByteAnalysis_DemandState) {
        // Don't record it if we can't reduce it.
        if demand.bytes.IsAll() {
            return;
        }
        if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
            PrintF(
                c"Recording partial Op %d, demanded bytes: %#04x\n".as_ptr(),
                rt::va!(Graph::Index(Self::input_graph(this), op).id(), demand.bytes.bytes() as u32),
            );
        }
        let unop = Operation::TryCast_Simd128UnaryOp(op);
        if !unop.is_null() {
            Self::RecordPartialOp_Simd128UnaryOp_ref(this, unop, demand);
        } else {
            let binop = Operation::TryCast_Simd128BinopOp(op);
            if !binop.is_null() {
                Self::RecordPartialOp_Simd128BinopOp_ref(this, binop, demand);
            } else {
                let shiftop = Operation::TryCast_Simd128ShiftOp(op);
                if !shiftop.is_null() {
                    Self::RecordPartialOp_Simd128ShiftOp_ref(this, shiftop, demand);
                } else {
                    let ternary = Operation::TryCast_Simd128TernaryOp(op);
                    if !ternary.is_null() {
                        Self::RecordPartialOp_Simd128TernaryOp_ref(this, ternary, demand);
                    } else {
                        let shuffle = Operation::TryCast_Simd128ShuffleOp(op);
                        if !shuffle.is_null() {
                            if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                                PrintF(
                                    c"Recording partial ShuffleOp %d, demanded lanes: %#04x\n".as_ptr(),
                                    rt::va!(
                                        Graph::Index(Self::input_graph(this), op).id(),
                                        demand.bytes.bytes() as u32
                                    ),
                                );
                            }
                            if Self::AddUserAndCheckFoundAll(this, &raw const (*shuffle).base.base.base, demand)
                                .to_bool()
                            {
                                if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                                    PrintF(
                                        c"Found all users (%d) of ShuffleOp %d, demanded lanes: %#04x\n".as_ptr(),
                                        rt::va!(
                                            (*op).saturated_use_count.GetMaybeSaturated() as i32,
                                            Graph::Index(Self::input_graph(this), op).id(),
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

    pub unsafe fn RecordPartialOp_Simd128UnaryOp_ref(
        this: *mut Self,
        unop: *const Simd128UnaryOp,
        mut demand: DemandedByteAnalysis_DemandState,
    ) {
        if Self::IsUnaryLowHalfOp((*unop).kind) || Self::IsUnaryPassThruOp((*unop).kind) {
            // If we've now visited this unop from all of its users, visit its
            // operand.
            let mut merged = Self::AddUserAndCheckFoundAll(this, &raw const (*unop).base.base.base, demand);
            if merged.to_bool() {
                demand = *optional_DemandState::op_deref(&raw mut merged);
                if Self::IsUnaryLowHalfOp((*unop).kind) {
                    DemandedBytes::HalveWithLimit(
                        &raw mut demand.bytes,
                        ElementSizeInBytes(Simd128UnaryOp::input_element_rep(unop)) as u8,
                    );
                } else if !Self::TrySearchThroughPassThru(
                    this,
                    &raw const (*unop).base.base.base,
                    &raw mut demand,
                    ElementSizeInBytes(Simd128UnaryOp::input_element_rep(unop)) as u8,
                ) {
                    return;
                }
                Self::Add(this, Simd128UnaryOp::input(unop).base, demand);
            }
        }
    }

    pub unsafe fn RecordPartialOp_Simd128BinopOp_ref(
        this: *mut Self,
        binop: *const Simd128BinopOp,
        mut demand: DemandedByteAnalysis_DemandState,
    ) {
        if Self::IsBinaryLowHalfOp((*binop).kind) || Self::IsBinaryPassThruOp((*binop).kind) {
            // If we've now visited this binop from all of its users, visit its
            // operands.
            let mut merged = Self::AddUserAndCheckFoundAll(this, &raw const (*binop).base.base.base, demand);
            if merged.to_bool() {
                demand = *optional_DemandState::op_deref(&raw mut merged);
                if Self::IsBinaryLowHalfOp((*binop).kind) {
                    DemandedBytes::HalveWithLimit(
                        &raw mut demand.bytes,
                        ElementSizeInBytes(Simd128BinopOp::input_element_rep_const(binop)) as u8,
                    );
                } else if !Self::TrySearchThroughPassThru(
                    this,
                    &raw const (*binop).base.base.base,
                    &raw mut demand,
                    ElementSizeInBytes(Simd128BinopOp::input_element_rep_const(binop)) as u8,
                ) {
                    return;
                }
                Self::Add(this, Simd128BinopOp::left(binop).base, demand);
                Self::Add(this, Simd128BinopOp::right(binop).base, demand);
            }
        }
    }

    pub unsafe fn RecordPartialOp_Simd128TernaryOp_ref(
        this: *mut Self,
        ternary: *const Simd128TernaryOp,
        mut demand: DemandedByteAnalysis_DemandState,
    ) {
        if Self::IsTernaryPassThruOp((*ternary).kind) {
            let mut merged = Self::AddUserAndCheckFoundAll(this, &raw const (*ternary).base.base.base, demand);
            if merged.to_bool() {
                demand = *optional_DemandState::op_deref(&raw mut merged);
                if !Self::TrySearchThroughPassThru(
                    this,
                    &raw const (*ternary).base.base.base,
                    &raw mut demand,
                    ElementSizeInBytes(Simd128TernaryOp::input_element_rep(ternary)) as u8,
                ) {
                    return;
                }
                Self::Add(this, Simd128TernaryOp::first(ternary).base, demand);
                Self::Add(this, Simd128TernaryOp::second(ternary).base, demand);
                Self::Add(this, Simd128TernaryOp::third(ternary).base, demand);
            }
        }
    }

    pub unsafe fn RecordPartialOp_Simd128ShiftOp_ref(
        this: *mut Self,
        shiftop: *const Simd128ShiftOp,
        mut demand: DemandedByteAnalysis_DemandState,
    ) {
        if Self::IsShiftPassThruOp((*shiftop).kind) {
            let mut merged = Self::AddUserAndCheckFoundAll(this, &raw const (*shiftop).base.base.base, demand);
            if merged.to_bool() {
                demand = *optional_DemandState::op_deref(&raw mut merged);
                if !Self::TrySearchThroughPassThru(
                    this,
                    &raw const (*shiftop).base.base.base,
                    &raw mut demand,
                    ElementSizeInBytes(Simd128ShiftOp::input_element_rep(shiftop)) as u8,
                ) {
                    return;
                }
                if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                    PrintF(
                        c"Found all users (%d) of ShiftOp %d, demanded lanes: %#04x\n".as_ptr(),
                        rt::va!(
                            (*shiftop).base.base.base.saturated_use_count.GetMaybeSaturated() as i32,
                            Graph::Index(Self::input_graph(this), &raw const (*shiftop).base.base.base).id(),
                            demand.bytes.bytes() as u32
                        ),
                    );
                }
                Self::Add(this, Simd128ShiftOp::input(shiftop).base, demand);
            }
        }
    }

    pub unsafe fn RevisitShuffle(this: *mut Self, shuffle: *const Simd128ShuffleOp, mut demanded: DemandedBytes) {
        // The shuffle may have been recorded previously because it had a single user,
        // but that user may have been used by multiple others. Once all those users
        // have been visited, we may now know that fewer bytes are demanded.
        let mut i: u32 = 0;
        while (i as usize) < ZoneVector_37e7::size(&raw const (*this).demanded_bytes_) {
            if (*ZoneVector_37e7::op_index(&raw mut (*this).demanded_bytes_, i as usize)).first
                == &raw const (*shuffle).base.base.base
            {
                (*ZoneVector_37e7::op_index(&raw mut (*this).demanded_bytes_, i as usize)).second = demanded;
                return;
            }
            i = i.wrapping_add(1);
        }
        if ZoneVector_37e7::size(&raw const (*this).demanded_bytes_) < Self::kMaxNumOperations as usize {
            ZoneVector_37e7::emplace_back_15e2(&raw mut (*this).demanded_bytes_, &mut { shuffle }, &raw mut demanded);
        } else if !(*this).demanded_limit_reached_ {
            if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                PrintF(c"Demanded elements limit reached in RevisitShuffle\n".as_ptr(), rt::va!());
            }
            (*this).demanded_limit_reached_ = true;
        }
    }

    pub unsafe fn Revisit(this: *mut Self) {
        for multi_user in rt::each(
            ZoneVector_MultiUserBits::begin(&raw mut (*this).to_revisit_),
            ZoneVector_MultiUserBits::end(&raw mut (*this).to_revisit_),
        ) {
            if (*multi_user).FoundAllUsers() {
                let op: *const Operation = (*multi_user).op();
                let shuffle = Operation::TryCast_Simd128ShuffleOp(op);
                if !shuffle.is_null() {
                    Self::RevisitShuffle(this, shuffle, (*multi_user).demand().bytes);
                }
            }
        }
        ZoneVector_MultiUserBits::clear(&raw mut (*this).to_revisit_);
        (*this).revisit_limit_reached_ = false;
    }
}

impl WasmShuffleAnalyzer_Reduction {
    pub unsafe fn Search_Operation_ref(
        this: *mut Self,
        op: *const Operation,
    ) -> WasmShuffleAnalyzer_Reduction_SearchResult {
        let binop = Operation::TryCast_Simd128BinopOp(op);
        if !binop.is_null() {
            return Self::Search_Simd128BinopOp_ref(this, binop);
        } else {
            let phi = Operation::TryCast_PhiOp(op);
            if !phi.is_null() {
                return Self::Search(this, phi);
            }
        }
        wasm_shuffle_analyzer_reduction_search_result::kContinue
    }
}

pub unsafe fn IsTopBottomInterleave(shuffle_op: *const Simd128ShuffleOp) -> bool {
    if !shuffle_op.is_null() && Simd128ShuffleOp::left(shuffle_op).base.op_eq(Simd128ShuffleOp::right(shuffle_op).base)
    {
        rt::local!(shuffle_bytes, array_u8_16);
        copy_n_aa3b(
            array_u8_16::begin_const(&raw const (*shuffle_op).shuffle),
            kSimd128Size,
            array_u8_16::begin(shuffle_bytes),
        );
        return SimdShuffle::TryMatchCanonical_array_u8_16_ref(shuffle_bytes)
            == simd_shuffle_canonical_shuffle::kS16x8TopBottomInterleave;
    }
    false
}

impl WasmShuffleAnalyzer_Reduction {
    pub unsafe fn Search_Simd128BinopOp_ref(
        this: *mut Self,
        binop: *const Simd128BinopOp,
    ) -> WasmShuffleAnalyzer_Reduction_SearchResult {
        let binop_index = Graph::Index(Self::input_graph(this), &raw const (*binop).base.base.base);
        if !unordered_set_OpIndex_1ff8::insert(&raw mut (*this).visited_.base, &raw const binop_index).second {
            return wasm_shuffle_analyzer_reduction_search_result::kContinue;
        }
        if (*binop).kind != simd128_binop_op_kind::kI32x4Add && (*binop).kind != simd128_binop_op_kind::kI32x4DotI8x16S
        {
            return wasm_shuffle_analyzer_reduction_search_result::kContinue;
        }
        unordered_set_OpIndex_1ff8::insert(&raw mut (*this).nodes_.base, &raw const binop_index);
        let left: *const Operation = Graph::Get_const(Self::input_graph(this), Simd128BinopOp::left(binop).base);
        let right: *const Operation = Graph::Get_const(Self::input_graph(this), Simd128BinopOp::right(binop).base);
        if (*binop).kind == simd128_binop_op_kind::kI32x4Add {
            if Self::Search_Operation_ref(this, left) == wasm_shuffle_analyzer_reduction_search_result::kAbort {
                return wasm_shuffle_analyzer_reduction_search_result::kAbort;
            }
            if Self::Search_Operation_ref(this, right) == wasm_shuffle_analyzer_reduction_search_result::kAbort {
                return wasm_shuffle_analyzer_reduction_search_result::kAbort;
            }
        } else if (*binop).kind == simd128_binop_op_kind::kI32x4DotI8x16S {
            if unordered_set_OpIndex_1ff8::contains(
                (*this).existing_dot_candidates_ as *const unordered_set_OpIndex_1ff8,
                &raw const binop_index,
            ) {
                if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                    PrintF(
                        c"Aborting reduction search at already discovered dot %d\n".as_ptr(),
                        rt::va!(binop_index.id()),
                    );
                }
                SmallVector_DotCandidate_2::clear(&raw mut (*this).dot_candidates_);
                return wasm_shuffle_analyzer_reduction_search_result::kAbort;
            }
            let shuffle_left = Operation::TryCast_Simd128ShuffleOp(left);
            let shuffle_right = Operation::TryCast_Simd128ShuffleOp(right);
            if IsTopBottomInterleave(shuffle_left) && IsTopBottomInterleave(shuffle_right) {
                if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                    PrintF(
                        c"Found a Dot candidate: %d\n".as_ptr(),
                        rt::va!(Graph::Index(Self::input_graph(this), &raw const (*binop).base.base.base).id()),
                    );
                }
                SmallVector_DotCandidate_2::emplace_back_OpIndex_V_Simd128_V_Simd128(
                    &raw mut (*this).dot_candidates_,
                    &mut Graph::Index(Self::input_graph(this), &raw const (*binop).base.base.base),
                    &mut Simd128ShuffleOp::left(shuffle_left),
                    &mut Simd128ShuffleOp::left(shuffle_right),
                );
            }
        }
        wasm_shuffle_analyzer_reduction_search_result::kContinue
    }

    pub unsafe fn Search(this: *mut Self, phi: *const PhiOp) -> WasmShuffleAnalyzer_Reduction_SearchResult {
        // We search through phis so we can support an in-loop reduction, and the
        // search supports unrolled loops too.
        let phi_index = Graph::Index(Self::input_graph(this), &raw const (*phi).base.base);
        if !unordered_set_OpIndex_1ff8::insert(&raw mut (*this).visited_.base, &raw const phi_index).second {
            return wasm_shuffle_analyzer_reduction_search_result::kContinue;
        }
        unordered_set_OpIndex_1ff8::insert(&raw mut (*this).nodes_.base, &raw const phi_index);
        if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
            PrintF(c"Found new phi %d\n".as_ptr(), rt::va!(phi_index.id()));
        }
        let range_1 = OperationT_PhiOp::inputs_const(phi as *const OperationT_PhiOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            if Self::Search_Operation_ref(this, Graph::Get_const(Self::input_graph(this), input))
                == wasm_shuffle_analyzer_reduction_search_result::kAbort
            {
                return wasm_shuffle_analyzer_reduction_search_result::kAbort;
            }
        }
        wasm_shuffle_analyzer_reduction_search_result::kContinue
    }

    // Iterate through all the discovered nodes and look at their users, which we
    // should have discovered them all. The other manual checks are for reduce node
    // users.
    pub unsafe fn UsesStayInReduction(this: *const Self, use_map: *const Simd128UseMap) -> bool {
        let mut begin_1 = unordered_set_OpIndex_1ff8::begin(&raw const (*this).nodes_.base);
        let end_1 = unordered_set_OpIndex_1ff8::end(&raw const (*this).nodes_.base);
        while op_ne___hash_const_iterator___hash_node_OpIndex_void_ptr_ptr_ref(begin_1, end_1) {
            let node = *begin_1.op_deref();
            let range_2 = UseMap::uses(use_map as *const UseMap, node);
            for use_ in rt::values(range_2.begin(), range_2.end()) {
                if unordered_set_OpIndex_1ff8::contains(&raw const (*this).nodes_.base, &raw const use_) {
                    continue;
                }
                let use_op: *const Operation = Graph::Get_const(Self::input_graph(this), use_);
                if (*use_op).saturated_use_count.Is(0) && !Operation::IsRequiredWhenUnused(use_op) {
                    continue;
                }
                // We allow any other I32x4AddReduce operation that we didn't discover as
                // part of the search.
                let reduce = Operation::TryCast_Simd128ReduceOp(use_op);
                if !reduce.is_null() {
                    if (*reduce).kind == simd128_reduce_op_kind::kI32x4AddReduce {
                        continue;
                    }
                }
                if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                    PrintF(c"Reduction node %d has outside user %d\n".as_ptr(), rt::va!(node.id(), use_.id()));
                }
                return false;
            }
            __hash_const_iterator___hash_node_OpIndex_void_ptr_ptr::op_inc(&raw mut begin_1);
        }
        true
    }
}

impl WasmShuffleAnalyzer {
    pub unsafe fn Run(this: *mut Self) {
        if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
            PrintF(c"Running WasmShuffleAnalyzer\n".as_ptr(), rt::va!());
        }
        let mut processed = Graph::block_count(Self::input_graph(this));
        while processed > 0 {
            let block_index = BlockIndex::new_u32(processed.wrapping_sub(1));
            if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                PrintF(c"BLOCK %d\n".as_ptr(), rt::va!(block_index.id()));
            }
            let block: *const Block = Graph::Get_BlockIndex_const(Self::input_graph(this), block_index);
            let mut idx_range = Graph::OperationIndices(Self::input_graph(this), block);
            let range_1 = Reversed_iterator_range_OpIndexIterator(&raw mut idx_range);
            let mut begin_1 = iterator_range_reverse_iterator_OpIndexIterator::begin(&raw const range_1);
            let end_1 = iterator_range_reverse_iterator_OpIndexIterator::end(&raw const range_1);
            while op_ne_OpIndexIterator_OpIndexIterator(begin_1, end_1) {
                let op_idx: OpIndex = begin_1.op_deref();
                let op: *const Operation = Graph::Get_const(Self::input_graph(this), op_idx);
                Self::Process(this, op);
                reverse_iterator_OpIndexIterator::op_inc(&raw mut begin_1);
            }
            DemandedByteAnalysis::Revisit(&raw mut (*this).demanded_byte_analysis_);
            processed = processed.wrapping_sub(1);
        }
    }

    pub unsafe fn Process(this: *mut Self, op: *const Operation) {
        if ShouldSkipOperation(op) {
            return;
        }
        let unop = Operation::TryCast_Simd128UnaryOp(op);
        if !unop.is_null() {
            Self::ProcessUnary(this, unop);
            return;
        }
        let binop = Operation::TryCast_Simd128BinopOp(op);
        if !binop.is_null() {
            Self::ProcessBinary(this, binop);
            return;
        }
        let shuffle_op = Operation::TryCast_Simd128ShuffleOp(op);
        if !shuffle_op.is_null() {
            Self::ProcessShuffle(this, shuffle_op);
            return;
        }
        let replace_op = Operation::TryCast_Simd128ReplaceLaneOp(op);
        if !replace_op.is_null() {
            Self::ProcessReplaceLane(this, replace_op);
            return;
        }
        let extract_op = Operation::TryCast_Simd128ExtractLaneOp_const(op);
        if !extract_op.is_null() {
            Self::ProcessExtractLane(this, extract_op);
            return;
        }
        let lane_op = Operation::TryCast_Simd128LaneMemoryOp(op);
        if !lane_op.is_null() {
            Self::ProcessLaneMemory(this, lane_op);
            return;
        }
        let reduce_op = Operation::TryCast_Simd128ReduceOp(op);
        if !reduce_op.is_null() {
            Self::ProcessReduce(this, reduce_op);
        }
    }

    pub unsafe fn ProcessUnary(this: *mut Self, unop: *const Simd128UnaryOp) {
        DemandedByteAnalysis::AddOp_Simd128UnaryOp_ref_DemandedBytes(
            &raw mut (*this).demanded_byte_analysis_,
            unop,
            DemandedBytes::All(),
        );
    }

    pub unsafe fn ProcessBinary(this: *mut Self, binop: *const Simd128BinopOp) {
        DemandedByteAnalysis::AddOp_DemandedBytes(
            &raw mut (*this).demanded_byte_analysis_,
            binop,
            DemandedBytes::All(),
        );
        Self::ProcessNarrowShuffle(this, binop);
    }

    pub unsafe fn ProcessReplaceLane(this: *mut Self, replace_op: *const Simd128ReplaceLaneOp) {
        // FP16 isn't supported.
        if (*replace_op).kind == simd128_replace_lane_op_kind::kF16x8 {
            return;
        }
        let load = Operation::TryCast_LoadOp_const(Graph::Get_const(
            Self::input_graph(this),
            Simd128ReplaceLaneOp::new_lane(replace_op).base,
        ));
        if !load.is_null() {
            let replace_bytes = ElementSizeInBytes(Simd128ReplaceLaneOp::element_rep((*replace_op).kind));
            if (*load).base.base.saturated_use_count.Is(1)
                && (*load).loaded_rep.SizeInBytes() as i32 == replace_bytes
                && !(*load).kind.tagged_base()
                && !(*load).kind.is_atomic()
            {
                Self::AddLoadLaneCandidate(this, load, replace_op);
            }
        }
    }

    pub unsafe fn ProcessExtractLane(this: *mut Self, extract_op: *const Simd128ExtractLaneOp) {
        DemandedByteAnalysis::AddOp_Simd128ExtractLaneOp_ref_DemandedBytes(
            &raw mut (*this).demanded_byte_analysis_,
            extract_op,
            DemandedBytes::All(),
        );
    }

    pub unsafe fn ProcessLaneMemory(this: *mut Self, lane_op: *const Simd128LaneMemoryOp) {
        DemandedByteAnalysis::AddOp_Simd128LaneMemoryOp_ref_DemandedBytes(
            &raw mut (*this).demanded_byte_analysis_,
            lane_op,
            DemandedBytes::All(),
        );
    }

    pub unsafe fn ProcessReduce(this: *mut Self, reduce_op: *const Simd128ReduceOp) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShuffleWindows {
    pub shuffle_out_window: WasmShuffleAnalyzer_ShuffleWindow,
    pub shuffle_in_window: WasmShuffleAnalyzer_ShuffleWindow,
}

// Searches for a contiguous window of size `shuffle_in_demanded` within
// `shuffle` such that all elements in the window are sourced from `side`, and
// all elements outside of the window are sourced from the other side. Returns
// both the matching output window and the corresponding input window if one
// exists. Examples accepted for the left side are: [ 9 ] [ 8, 9 ]
// [ 2, 3, 4, 5 ] [ 5, 4, 3, 2 ] [ 3, 2, 5, 4 ] [ 3, 3, 3, 3 ]
// [ 0, 2, 4, 6, 8, 10, 12, 14 ]. In these cases, we also have to ensure
// that there's not another instance of a value 0-15 in the shuffle.
pub unsafe fn GetWindows(
    shuffle_in: *const Simd128ShuffleOp,
    shuffle_out: *const Simd128ShuffleOp,
    shuffle: span_const_u8,
    side: ShuffleSide,
    shuffle_in_demanded: DemandedBytes,
) -> optional_ShuffleWindows {
    let window_size = shuffle_in_demanded.bytes() as usize;
    if window_size > shuffle.size() {
        return optional_ShuffleWindows::new();
    }
    let in_range = GetWindows_Lambda { side };
    // Sliding window over the demanded shuffle output bytes. Stop once a full
    // window would exceed bounds.
    let mut i: usize = 0;
    while i.wrapping_add(window_size) <= shuffle.size() {
        'next: {
            let before: span_const_u8 = shuffle.first(i);
            let window: span_const_u8 = shuffle.subspan(i, window_size);
            let after: span_const_u8 = shuffle.subspan(i.wrapping_add(window_size), dynamic_extent);
            // Test for a valid range in the window, with no other instances of
            // in_range.
            if __Cr_all_of___wrap_iter_const_u8_ptr_Lambda___wrap_iter_const_u8_ptr___wrap_iter_const_u8_p_f3aed(
                window.begin(),
                window.end(),
                in_range,
            ) && none_of___wrap_iter_const_u8_ptr_Lambda(after.begin(), after.end(), in_range)
                && none_of___wrap_iter_const_u8_ptr_Lambda(before.begin(), before.end(), in_range)
            {
                let shuffle_out_window =
                    WasmShuffleAnalyzer_ShuffleWindow::new(shuffle_out, i as u8, shuffle_in_demanded);
                let input_demanded: DemandedBytes = shuffle_out_window.InputDemanded();
                let input_begin = (shuffle_out_window.LowestInputByte() as i32 % kSimd128Size) as u8;
                // InputDemanded will round up to the nearest power of two, so ensure that
                // the range is still in-bounds.
                if (input_begin as i32).wrapping_add(input_demanded.bytes() as i32) > kSimd128Size {
                    break 'next;
                }
                let shuffle_in_window = WasmShuffleAnalyzer_ShuffleWindow::new(shuffle_in, input_begin, input_demanded);
                return optional_ShuffleWindows::new_ShuffleWindows_0(&mut ShuffleWindows {
                    shuffle_out_window,
                    shuffle_in_window,
                });
            }
        }
        i = i.wrapping_add(1);
    }
    optional_ShuffleWindows::new()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetWindows_Lambda {
    pub side: ShuffleSide,
}

impl GetWindows_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u8) -> bool { InRange(i, (*this).side) }
}

impl WasmShuffleAnalyzer {
    pub unsafe fn ProcessShuffleOfShuffle(
        this: *mut Self,
        shuffle_in: *const Simd128ShuffleOp,
        shuffle_out: *const Simd128ShuffleOp,
        side: ShuffleSide,
    ) -> bool {
        // If shuffle_out is already scheduled to be shifted to expose a specific
        // window at index 0, its unshifted elements cannot be used as shuffle_out
        // without conflicting coordinate transformations.
        if Self::IsShuffleToShift(this, shuffle_out) {
            return false;
        }
        let shuffle_out_demanded = Self::GetDemandedBytes(this, &raw const (*shuffle_out).base.base.base);
        let shuffle_out_bytes = span_const_u8::new_const_u8_ptr(
            array_u8_16::data_const(&raw const (*shuffle_out).shuffle),
            shuffle_out_demanded.bytes() as usize,
        );
        {
            let mut t_1 = rt::room!([i32; 4]);
            *(&raw mut t_1 as *mut i32) = 8;
            *(&raw mut t_1 as *mut i32).add(1) = 4;
            *(&raw mut t_1 as *mut i32).add(2) = 2;
            *(&raw mut t_1 as *mut i32).add(3) = 1;
            let range_1 = initializer_list_i32 { __begin_: &raw mut t_1 as *const i32, __size_: 4 };
            for at_1 in rt::each(range_1.begin(), range_1.end()) {
                let bytes = *at_1 as u8;
                let shuffle_in_demanded = DemandedBytes::Low(bytes);
                let mut maybe_windows =
                    GetWindows(shuffle_in, shuffle_out, shuffle_out_bytes, side, shuffle_in_demanded);
                if optional_ShuffleWindows::to_bool(&raw const maybe_windows) {
                    let mut shuffle_out_window =
                        (*optional_ShuffleWindows::op_arrow(&raw mut maybe_windows)).shuffle_out_window;
                    let mut shuffle_in_window =
                        (*optional_ShuffleWindows::op_arrow(&raw mut maybe_windows)).shuffle_in_window;
                    if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                        PrintF(
                            c"Found a window of size %d starting at index %d.\n".as_ptr(),
                            rt::va!(
                                shuffle_out_window.OutputDemanded().bytes() as i32,
                                shuffle_out_window.begin_index() as i32
                            ),
                        );
                    }
                    if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                        if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                            PrintF(
                                c"%d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d, %d\n".as_ptr(),
                                rt::va!(
                                    *array_u8_16::op_index_const(&raw const (*shuffle_out).shuffle, 0) as i32,
                                    *array_u8_16::op_index_const(&raw const (*shuffle_out).shuffle, 1) as i32,
                                    *array_u8_16::op_index_const(&raw const (*shuffle_out).shuffle, 2) as i32,
                                    *array_u8_16::op_index_const(&raw const (*shuffle_out).shuffle, 3) as i32,
                                    *array_u8_16::op_index_const(&raw const (*shuffle_out).shuffle, 4) as i32,
                                    *array_u8_16::op_index_const(&raw const (*shuffle_out).shuffle, 5) as i32,
                                    *array_u8_16::op_index_const(&raw const (*shuffle_out).shuffle, 6) as i32,
                                    *array_u8_16::op_index_const(&raw const (*shuffle_out).shuffle, 7) as i32,
                                    *array_u8_16::op_index_const(&raw const (*shuffle_out).shuffle, 8) as i32,
                                    *array_u8_16::op_index_const(&raw const (*shuffle_out).shuffle, 9) as i32,
                                    *array_u8_16::op_index_const(&raw const (*shuffle_out).shuffle, 10) as i32,
                                    *array_u8_16::op_index_const(&raw const (*shuffle_out).shuffle, 11) as i32,
                                    *array_u8_16::op_index_const(&raw const (*shuffle_out).shuffle, 12) as i32,
                                    *array_u8_16::op_index_const(&raw const (*shuffle_out).shuffle, 13) as i32,
                                    *array_u8_16::op_index_const(&raw const (*shuffle_out).shuffle, 14) as i32,
                                    *array_u8_16::op_index_const(&raw const (*shuffle_out).shuffle, 15) as i32
                                ),
                            );
                        }
                    }
                    if shuffle_in_window.OutputDemanded().IsAll() {
                        continue;
                    }
                    if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                        PrintF(
                            c"Incoming ShuffleOp can be reduced to %d bytes, from byte %d\n".as_ptr(),
                            rt::va!(
                                shuffle_in_window.OutputDemanded().bytes() as i32,
                                shuffle_in_window.begin_index() as i32
                            ),
                        );
                    }
                    if shuffle_out_window.InputRequiresShift() {
                        // shuffle_in needs to write the selected shuffle_in_demanded_bytes of
                        // bytes into its LSBs.
                        SmallVector_ShuffleWindow_8_c37c::emplace_back_ShuffleWindow_ref(
                            &raw mut (*this).shuffles_to_shift_.base,
                            &raw mut shuffle_in_window,
                        );
                        // shuffle_out.shuffle will need to be updated to read the modified
                        // shuffle_in.
                        SmallVector_ShuffleWindow_8_c37c::emplace_back_ShuffleWindow_ref(
                            &raw mut (*this).shuffles_to_read_shifted_.base,
                            &raw mut shuffle_out_window,
                        );
                    }
                    // shuffle_in will be reduced.
                    DemandedByteAnalysis::RecordOp_DemandedBytes(
                        &raw mut (*this).demanded_byte_analysis_,
                        &raw const (*shuffle_in).base.base.base,
                        shuffle_in_window.OutputDemanded(),
                    );
                    return true;
                }
            }
        }
        false
    }

    pub unsafe fn CouldLoadPair(this: *const Self, load0: *const LoadOp, load1: *const LoadOp) -> bool {
        // Before adding a candidate, ensure that the loads can be scheduled together
        // and that the accesses are consecutive.
        if !(*load0).kind.op_eq((*load1).kind) {
            return false;
        }
        // Only try this for loads in the same block.
        if Graph::BlockIndexOf_Operation_ref(Self::input_graph(this), &raw const (*load0).base.base)
            .op_ne(Graph::BlockIndexOf_Operation_ref(Self::input_graph(this), &raw const (*load1).base.base))
        {
            return false;
        }
        if LoadOp::base(load0).op_ne(LoadOp::base(load1)) {
            return false;
        }
        if op_ne(LoadOp::index(load0), LoadOp::index(load1)) {
            return false;
        }
        // TODO(sparker): Can we use absolute diff..? I guess this would require
        // some permutation after the load.
        if (*load1).offset.wrapping_sub((*load0).offset) != kSimd128Size {
            return false;
        }
        // Calculate whether second can be moved next to first by comparing the
        // effects through the sequence of operations in between.
        let CanReschedule = WasmShuffleAnalyzer_CouldLoadPair_Lambda { this_: this };
        let mut first_idx = Graph::Index(Self::input_graph(this), &raw const (*load0).base.base);
        let mut second_idx = Graph::Index(Self::input_graph(this), &raw const (*load1).base.base);
        if first_idx.offset() > second_idx.offset() {
            swap_OpIndex(&raw mut first_idx, &raw mut second_idx);
        }
        WasmShuffleAnalyzer_CouldLoadPair_Lambda::call(&raw const CanReschedule, first_idx, second_idx)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleAnalyzer_CouldLoadPair_Lambda {
    pub this_: *const WasmShuffleAnalyzer,
}

impl WasmShuffleAnalyzer_CouldLoadPair_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, first_idx: OpIndex, second_idx: OpIndex) -> bool {
        let second: *const Operation = Graph::Get_const(WasmShuffleAnalyzer::input_graph((*this).this_), second_idx);
        let second_effects = Operation::Effects(second);
        let mut prev_idx = Graph::PreviousIndex(WasmShuffleAnalyzer::input_graph((*this).this_), second_idx);
        let second_is_trapping_load = Operation::IsTrappingLoad(second);
        while prev_idx.op_ne(first_idx) {
            let prev_op: *const Operation = Graph::Get_const(WasmShuffleAnalyzer::input_graph((*this).this_), prev_idx);
            let prev_effects = Operation::Effects(prev_op);
            let both_protected: bool = second_is_trapping_load && Operation::IsTrappingLoad(prev_op);
            if both_protected && CannotSwapTrappingLoads(prev_effects, second_effects) {
                return false;
            } else if CannotSwapOperations(prev_effects, second_effects) {
                return false;
            }
            prev_idx = Graph::PreviousIndex(WasmShuffleAnalyzer::input_graph((*this).this_), prev_idx);
        }
        true
    }
}

impl WasmShuffleAnalyzer {
    pub unsafe fn AddLoadMultipleCandidate(
        this: *mut Self,
        even_shuffle: *const Simd128ShuffleOp,
        odd_shuffle: *const Simd128ShuffleOp,
        left: *const LoadOp,
        right: *const LoadOp,
        mut kind: Simd128LoadPairDeinterleaveOp_Kind,
    ) {
        if Self::CouldLoadPair(this, left, right) {
            SmallVector_DeinterleaveLoadCandidate_8::emplace_back_Kind_ref_a845(
                &raw mut (*this).deinterleave_load_candidates_,
                &raw mut kind,
                left,
                right,
                even_shuffle,
                odd_shuffle,
            );
        }
    }

    pub unsafe fn ProcessShuffleOfLoads(
        this: *mut Self,
        shuffle: *const Simd128ShuffleOp,
        left: *const LoadOp,
        right: *const LoadOp,
    ) {
        // We're looking for two shuffle users of these two loads, so ensure the
        // number of users doesn't exceed two.
        if !(*left).base.base.saturated_use_count.Is(2) || !(*right).base.base.saturated_use_count.Is(2) {
            return;
        }
        // Look for even and odd shuffles. If we find one, then also check if we've
        // already found another shuffle, performing the opposite action, on the same
        // two loads. And if this is true, then we add a candidate including both
        // shuffles and both loads.
        let AddShuffle = WasmShuffleAnalyzer_ProcessShuffleOfLoads_Lambda { this_: this, shuffle, left, right };
        if Self::GetDemandedBytes(this, &raw const (*shuffle).base.base.base).IsAll() {
            // Full width shuffles.
            rt::local!(shuffle_bytes, array_u8_16);
            copy_n_aa3b(
                array_u8_16::begin_const(&raw const (*shuffle).shuffle),
                kSimd128Size,
                array_u8_16::begin(shuffle_bytes),
            );
            let canonical = SimdShuffle::TryMatchCanonical_array_u8_16_ref(shuffle_bytes);
            match canonical {
                simd_shuffle_canonical_shuffle::kS64x2Even => {
                    WasmShuffleAnalyzer_ProcessShuffleOfLoads_Lambda::call(
                        &raw const AddShuffle,
                        &raw mut (*this).even_64x2_shuffles_,
                        &raw const (*this).odd_64x2_shuffles_,
                        true,
                        simd128_load_pair_deinterleave_op_kind::k64x4,
                    );
                }
                simd_shuffle_canonical_shuffle::kS64x2Odd => {
                    WasmShuffleAnalyzer_ProcessShuffleOfLoads_Lambda::call(
                        &raw const AddShuffle,
                        &raw mut (*this).odd_64x2_shuffles_,
                        &raw const (*this).even_64x2_shuffles_,
                        false,
                        simd128_load_pair_deinterleave_op_kind::k64x4,
                    );
                }
                simd_shuffle_canonical_shuffle::kS32x4Even => {
                    WasmShuffleAnalyzer_ProcessShuffleOfLoads_Lambda::call(
                        &raw const AddShuffle,
                        &raw mut (*this).even_32x4_shuffles_,
                        &raw const (*this).odd_32x4_shuffles_,
                        true,
                        simd128_load_pair_deinterleave_op_kind::k32x8,
                    );
                }
                simd_shuffle_canonical_shuffle::kS32x4Odd => {
                    WasmShuffleAnalyzer_ProcessShuffleOfLoads_Lambda::call(
                        &raw const AddShuffle,
                        &raw mut (*this).odd_32x4_shuffles_,
                        &raw const (*this).even_32x4_shuffles_,
                        false,
                        simd128_load_pair_deinterleave_op_kind::k32x8,
                    );
                }
                simd_shuffle_canonical_shuffle::kS16x8Even => {
                    WasmShuffleAnalyzer_ProcessShuffleOfLoads_Lambda::call(
                        &raw const AddShuffle,
                        &raw mut (*this).even_16x8_shuffles_,
                        &raw const (*this).odd_16x8_shuffles_,
                        true,
                        simd128_load_pair_deinterleave_op_kind::k16x16,
                    );
                }
                simd_shuffle_canonical_shuffle::kS16x8Odd => {
                    WasmShuffleAnalyzer_ProcessShuffleOfLoads_Lambda::call(
                        &raw const AddShuffle,
                        &raw mut (*this).odd_16x8_shuffles_,
                        &raw const (*this).even_16x8_shuffles_,
                        false,
                        simd128_load_pair_deinterleave_op_kind::k16x16,
                    );
                }
                simd_shuffle_canonical_shuffle::kS8x16Even => {
                    WasmShuffleAnalyzer_ProcessShuffleOfLoads_Lambda::call(
                        &raw const AddShuffle,
                        &raw mut (*this).even_8x16_shuffles_,
                        &raw const (*this).odd_8x16_shuffles_,
                        true,
                        simd128_load_pair_deinterleave_op_kind::k8x32,
                    );
                }
                simd_shuffle_canonical_shuffle::kS8x16Odd => {
                    WasmShuffleAnalyzer_ProcessShuffleOfLoads_Lambda::call(
                        &raw const AddShuffle,
                        &raw mut (*this).odd_8x16_shuffles_,
                        &raw const (*this).even_8x16_shuffles_,
                        false,
                        simd128_load_pair_deinterleave_op_kind::k8x32,
                    );
                }
                _ => {}
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleAnalyzer_ProcessShuffleOfLoads_Lambda {
    pub this_: *mut WasmShuffleAnalyzer,
    pub shuffle: *const Simd128ShuffleOp,
    pub left: *const LoadOp,
    pub right: *const LoadOp,
}

impl WasmShuffleAnalyzer_ProcessShuffleOfLoads_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        shuffles: *mut SmallZoneVector_const_Simd128ShuffleOp_ptr_8,
        other_shuffles: *const SmallZoneVector_const_Simd128ShuffleOp_ptr_8,
        is_even: bool,
        kind: Simd128LoadPairDeinterleaveOp_Kind,
    ) {
        SmallVector_ab9d::push_back(shuffles as *mut SmallVector_ab9d, (*this).shuffle);
        let mut other_shuffle =
            WasmShuffleAnalyzer::GetOtherShuffleUser((*this).this_, (*this).left, (*this).right, other_shuffles);
        if other_shuffle.to_bool() {
            if is_even {
                WasmShuffleAnalyzer::AddLoadMultipleCandidate(
                    (*this).this_,
                    (*this).shuffle,
                    *optional_const_Simd128ShuffleOp_ptr::value(&raw mut other_shuffle),
                    (*this).left,
                    (*this).right,
                    kind,
                );
            } else {
                WasmShuffleAnalyzer::AddLoadMultipleCandidate(
                    (*this).this_,
                    *optional_const_Simd128ShuffleOp_ptr::value(&raw mut other_shuffle),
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
    // If 'input' is only used by 'shuffle' we may be able to reduce input
    // based upon the most-significant byte used by shuffle.
    pub unsafe fn TryReduceFromMSB(
        this: *mut Self,
        input: OpIndex,
        shuffle: *const Simd128ShuffleOp,
        side: ShuffleSide,
    ) {
        let shift_window = Self::FindShiftWindow(this, shuffle);
        let start_index = if !shift_window.is_null() { (*shift_window).begin_index() as i32 } else { 0i32 } as u8;
        let count: u8 = if !shift_window.is_null() {
            (*shift_window).OutputDemanded().bytes()
        } else {
            Self::GetDemandedBytes(this, &raw const (*shuffle).base.base.base).bytes()
        };
        let mut max = optional_u8::new();
        for i in 0..count as u32 {
            let index = *array_u8_16::op_index_const(
                &raw const (*shuffle).shuffle,
                (start_index as u32).wrapping_add(i) as usize,
            );
            if InRange(index, side) {
                max = optional_u8::__Cr_new_u8_ref_0_u8_ref_389_e60a4(
                    ((index as i32 % kSimd128Size) as u8).max(optional_u8::value_or_u8(&raw const max, &mut 0)),
                );
            }
        }
        if max.to_bool() {
            if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                PrintF(
                    c"Can reduce Op %d based upon max used index: %d\n".as_ptr(),
                    rt::va!(input.id(), *optional_u8::value(&raw mut max) as i32),
                );
            }
            DemandedByteAnalysis::Add_DemandedBytes(
                &raw mut (*this).demanded_byte_analysis_,
                input,
                DemandedBytes::LowFromMaxShuffleIndex(*optional_u8::value(&raw mut max)),
            );
        }
    }

    pub unsafe fn ProcessShuffle(this: *mut Self, shuffle: *const Simd128ShuffleOp) {
        let mut reduced_left: bool = false;
        let mut reduced_right: bool = false;
        let left: *const Operation = Graph::Get_const(Self::input_graph(this), Simd128ShuffleOp::left(shuffle).base);
        let right: *const Operation = Graph::Get_const(Self::input_graph(this), Simd128ShuffleOp::right(shuffle).base);
        if (*shuffle).kind != simd128_shuffle_op_kind::kI8x16 {
            return;
        }
        // Experimental flags controls the generation of deinterleaving loads.
        if FlagValues::wasm_deinterleave_loads.to_bool() {
            let load_left = Operation::TryCast_LoadOp_const(left);
            let load_right = Operation::TryCast_LoadOp_const(right);
            // TODO(sparker): Handle I8x8 shuffles, which will likely mean that the
            // input to the shuffles are Simd128LoadTransformOp::Load64Zero.
            if !load_left.is_null() && !load_right.is_null() {
                Self::ProcessShuffleOfLoads(this, shuffle, load_left, load_right);
                return;
            }
        }
        // Experimental flags controls reducing shuffles depending on specific bit
        // patterns.
        if FlagValues::future_wasm_simd_opt.to_bool() {
            let shuffle_left = Operation::TryCast_Simd128ShuffleOp(left);
            let shuffle_right = Operation::TryCast_Simd128ShuffleOp(right);
            if !shuffle_left.is_null()
                && (*shuffle_left).kind == simd128_shuffle_op_kind::kI8x16
                && (*shuffle_left).base.base.base.saturated_use_count.Is(1)
            {
                reduced_left = Self::ProcessShuffleOfShuffle(this, shuffle_left, shuffle, shuffle_side::kLeft);
            }
            if !shuffle_right.is_null()
                && (*shuffle_right).kind == simd128_shuffle_op_kind::kI8x16
                && (*shuffle_right).base.base.base.saturated_use_count.Is(1)
            {
                reduced_right = Self::ProcessShuffleOfShuffle(this, shuffle_right, shuffle, shuffle_side::kRight);
            }
        }
        let max_uses =
            if Simd128ShuffleOp::left(shuffle).base.op_eq(Simd128ShuffleOp::right(shuffle).base) { 2i32 } else { 1i32 }
                as u8;
        if !reduced_left && (*left).saturated_use_count.Is(max_uses as i32) {
            Self::TryReduceFromMSB(this, Simd128ShuffleOp::left(shuffle).base, shuffle, shuffle_side::kLeft);
        }
        if !reduced_right && (*right).saturated_use_count.Is(max_uses as i32) {
            Self::TryReduceFromMSB(this, Simd128ShuffleOp::right(shuffle).base, shuffle, shuffle_side::kRight);
        }
    }
}

pub unsafe fn GetNarrowShuffleMask_1(lower_lanes: *const array_u8_8, upper_lanes: *const array_u8_8) -> array_u8_16 {
    let mut replacement_mask = array_u8_16 { __elems_: [0; 16] };
    let write_mask_half = GetNarrowShuffleMask_1_Lambda { replacement_mask: &raw mut replacement_mask };
    GetNarrowShuffleMask_1_Lambda::call(&raw const write_mask_half, lower_lanes, 0);
    GetNarrowShuffleMask_1_Lambda::call(&raw const write_mask_half, upper_lanes, kSimd128HalfSize);
    replacement_mask
}

pub unsafe fn GetNarrowShuffleMask_2(lower_lanes: *const array_u8_8, upper_lanes: *const array_u8_8) -> array_u8_16 {
    let mut replacement_mask = array_u8_16 { __elems_: [0; 16] };
    let write_mask_half = GetNarrowShuffleMask_2_Lambda { replacement_mask: &raw mut replacement_mask };
    GetNarrowShuffleMask_2_Lambda::call(&raw const write_mask_half, lower_lanes, 0);
    GetNarrowShuffleMask_2_Lambda::call(&raw const write_mask_half, upper_lanes, kSimd128HalfSize);
    replacement_mask
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNarrowShuffleMask_1_Lambda {
    pub replacement_mask: *mut array_u8_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNarrowShuffleMask_2_Lambda {
    pub replacement_mask: *mut array_u8_16,
}

impl GetNarrowShuffleMask_1_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, lanes: *const array_u8_8, output_byte_offset: i32) {
        // Number of lanes after both inputs' lowest eight bytes were widened.
        let lanes_per_input: i32 = kSimd128HalfSize / 1;
        for output_lane in 0..lanes_per_input {
            let source_lane = *array_u8_8::op_index_const(lanes, output_lane as usize);
            // Second widened vector's indices start after the first's indices.
            let source_offset = if (source_lane as i32) < lanes_per_input {
                source_lane as i32
            } else {
                kSimd128Size.wrapping_add((source_lane as i32).wrapping_sub(lanes_per_input))
            } as u8;
            let replacement_byte_offset: i32 = output_byte_offset.wrapping_add(output_lane);
            // Select each byte of the original lane.
            for byte in 0..1i32 {
                *array_u8_16::op_index((*this).replacement_mask, replacement_byte_offset.wrapping_add(byte) as usize) =
                    source_offset.wrapping_add(byte as u8);
            }
        }
    }
}

impl GetNarrowShuffleMask_2_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, lanes: *const array_u8_8, output_byte_offset: i32) {
        // Number of lanes after both inputs' lowest eight bytes were widened.
        let lanes_per_input: i32 = kSimd128HalfSize / 2;
        for output_lane in 0..lanes_per_input {
            let source_lane = *array_u8_8::op_index_const(lanes, output_lane as usize);
            // Second widened vector's indices start after the first's indices.
            let source_offset = if (source_lane as i32) < lanes_per_input {
                (source_lane as i32).wrapping_mul(2)
            } else {
                kSimd128Size.wrapping_add((source_lane as i32).wrapping_sub(lanes_per_input).wrapping_mul(2))
            } as u8;
            let replacement_byte_offset: i32 = output_byte_offset.wrapping_add(output_lane.wrapping_mul(2));
            // Select each byte of the original lane.
            for byte in 0..2i32 {
                *array_u8_16::op_index((*this).replacement_mask, replacement_byte_offset.wrapping_add(byte) as usize) =
                    source_offset.wrapping_add(byte as u8);
            }
        }
    }
}

impl WasmShuffleAnalyzer {
    // Reduce low-half widens, lower/upper-half shuffles and narrowing with the
    // same signedness into one shuffle of the byte or half-word inputs.
    pub unsafe fn ProcessNarrowShuffle(this: *mut Self, binop: *const Simd128BinopOp) {
        let mut low_widen_kind: Simd128UnaryOp_Kind = 0;
        match (*binop).kind {
            simd128_binop_op_kind::kI8x16SConvertI16x8 => {
                low_widen_kind = simd128_unary_op_kind::kI16x8SConvertI8x16Low;
            }
            simd128_binop_op_kind::kI8x16UConvertI16x8 => {
                low_widen_kind = simd128_unary_op_kind::kI16x8UConvertI8x16Low;
            }
            simd128_binop_op_kind::kI16x8SConvertI32x4 => {
                low_widen_kind = simd128_unary_op_kind::kI32x4SConvertI16x8Low;
            }
            simd128_binop_op_kind::kI16x8UConvertI32x4 => {
                low_widen_kind = simd128_unary_op_kind::kI32x4UConvertI16x8Low;
            }
            _ => return,
        }
        let graph: *const Graph = Self::input_graph(this);
        let lower = Operation::TryCast_Simd128ShuffleOp(Graph::Get_const(graph, Simd128BinopOp::left(binop).base));
        let upper = Operation::TryCast_Simd128ShuffleOp(Graph::Get_const(graph, Simd128BinopOp::right(binop).base));
        if lower.is_null()
            || upper.is_null()
            || (*lower).kind != simd128_shuffle_op_kind::kI8x16
            || (*upper).kind != simd128_shuffle_op_kind::kI8x16
            || Simd128ShuffleOp::left(lower).base.op_ne(Simd128ShuffleOp::left(upper).base)
            || Simd128ShuffleOp::right(lower).base.op_ne(Simd128ShuffleOp::right(upper).base)
        {
            return;
        }
        let ext1 = Operation::TryCast_Simd128UnaryOp(Graph::Get_const(graph, Simd128ShuffleOp::left(lower).base));
        let ext2 = Operation::TryCast_Simd128UnaryOp(Graph::Get_const(graph, Simd128ShuffleOp::right(lower).base));
        // Check the low-half widens' width and signedness matches the narrowing op.
        if ext1.is_null() || ext2.is_null() || (*ext1).kind != low_widen_kind || (*ext2).kind != low_widen_kind {
            return;
        }
        let lower_indices = array_u8_16::data_const(&raw const (*lower).shuffle);
        let upper_indices = array_u8_16::data_const(&raw const (*upper).shuffle);
        let mut lower_mask = array_u8_8 { __elems_: [0; 8] };
        let mut upper_mask = array_u8_8 { __elems_: [0; 8] };
        let mut replacement_mask = array_u8_16 { __elems_: [0; 16] };
        if low_widen_kind == simd128_unary_op_kind::kI16x8SConvertI8x16Low
            || low_widen_kind == simd128_unary_op_kind::kI16x8UConvertI8x16Low
        {
            if !SimdShuffle::TryMatch16x8Shuffle(lower_indices, array_u8_8::data(&raw mut lower_mask))
                || !SimdShuffle::TryMatch16x8Shuffle(upper_indices, array_u8_8::data(&raw mut upper_mask))
            {
                return;
            }
            replacement_mask = GetNarrowShuffleMask_1(&raw const lower_mask, &raw const upper_mask);
        } else {
            if !SimdShuffle::TryMatch32x4Shuffle(lower_indices, array_u8_8::data(&raw mut lower_mask))
                || !SimdShuffle::TryMatch32x4Shuffle(upper_indices, array_u8_8::data(&raw mut upper_mask))
            {
                return;
            }
            replacement_mask = GetNarrowShuffleMask_2(&raw const lower_mask, &raw const upper_mask);
        }
        SmallVector_NarrowShuffleCandidate_4::push_back(
            &raw mut (*this).narrow_shuffle_candidates_,
            WasmShuffleAnalyzer_NarrowShuffleCandidate {
                narrow: Graph::Index(Self::input_graph(this), &raw const (*binop).base.base.base),
                left: Simd128UnaryOp::input(ext1).base,
                right: Simd128UnaryOp::input(ext2).base,
                shuffle: replacement_mask,
            },
        );
    }
}

pub type ShuffleSide = u8;
pub mod shuffle_side {
    pub const kLeft: u8 = 0;
    pub const kRight: u8 = 1;
}

#[inline]
pub unsafe fn InRange(byte_index: u8, side: ShuffleSide) -> bool {
    let left_lower: u8 = 0;
    let left_upper: u8 = 15;
    let right_lower: u8 = 16;
    let right_upper: u8 = 31;
    if side == shuffle_side::kLeft {
        byte_index >= left_lower && byte_index <= left_upper
    } else {
        byte_index >= right_lower && byte_index <= right_upper
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DemandedBytes {
    pub bytes_: u8,
}

impl DemandedBytes {
    #[inline]
    pub unsafe fn Low_8() -> Self { Self::new(8) }

    #[inline]
    pub unsafe fn Low_1() -> Self { Self::new(1) }

    #[inline]
    pub unsafe fn Low_2() -> Self { Self::new(2) }

    #[inline]
    pub unsafe fn Low_4() -> Self { Self::new(4) }

    #[inline]
    pub unsafe fn Low_16() -> Self { Self::new(16) }

    #[inline]
    pub unsafe fn All() -> Self { Self::Low_16() }

    #[inline]
    pub unsafe fn Low(num_bytes: u8) -> Self {
        match num_bytes {
            1 => Self::Low_1(),
            2 => Self::Low_2(),
            4 => Self::Low_4(),
            8 => Self::Low_8(),
            16 => Self::Low_16(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn LowFromTotalBytes(total_bytes: u8) -> Self { Self::Low(bit_ceil_u8(total_bytes)) }

    #[inline]
    pub unsafe fn LowFromLane(bytes_per_lane: u8, lane_index: u8) -> Self {
        let total_bytes: u8 = bytes_per_lane.wrapping_mul(lane_index.wrapping_add(1));
        Self::LowFromTotalBytes(total_bytes)
    }

    #[inline]
    pub unsafe fn LowFromMaxShuffleIndex(index: u8) -> Self {
        Self::Low(bit_ceil_u8(1i32.wrapping_add(index as i32 % kSimd128Size) as u8))
    }

    // Halve the number of demanded low bytes, to a limit.
    #[inline]
    pub unsafe fn HalveWithLimit(this: *mut Self, min_bytes: u8) {
        if (*this).bytes() <= min_bytes {
            return;
        }
        (*this).bytes_ >>= 1;
    }

    #[inline]
    pub unsafe fn Max(this: *mut Self, demanded: Self) {
        if demanded.bytes() > (*this).bytes() {
            (*this).bytes_ = demanded.bytes();
        }
    }

    #[inline]
    pub unsafe fn WidenToLaneBoundary(this: *mut Self, bytes_per_lane: u8) {
        (*this).bytes_ = (*this).bytes_.max(bytes_per_lane);
    }

    #[inline]
    pub unsafe fn IsLow(self, num_bytes: u8) -> bool { self.bytes() == num_bytes }

    #[inline]
    pub unsafe fn IsAll(self) -> bool { self.IsLow(kSimd128Size as u8) }

    #[inline]
    pub unsafe fn GetShuffleKind(self) -> Simd128ShuffleOp_Kind {
        if self.IsLow(1) {
            return simd128_shuffle_op_kind::kI8x1;
        }
        if self.IsLow(2) {
            return simd128_shuffle_op_kind::kI8x2;
        }
        if self.IsLow(4) {
            return simd128_shuffle_op_kind::kI8x4;
        }
        if self.IsLow(8) {
            return simd128_shuffle_op_kind::kI8x8;
        }
        if self.IsLow(16) {
            return simd128_shuffle_op_kind::kI8x16;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn bytes(self) -> u8 { self.bytes_ }

    #[inline]
    pub unsafe fn new(bytes: u8) -> Self { Self { bytes_: bytes } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DemandedByteAnalysis {
    pub phase_zone_: *mut Zone,
    pub input_graph_: *const Graph,
    pub demanded_bytes_: ZoneVector_37e7,
    pub to_revisit_: ZoneVector_MultiUserBits,
    pub visited_: ZoneUnorderedSet_const_Operation_ptr,
    pub demanded_limit_reached_: bool,
    pub revisit_limit_reached_: bool,
}

impl DemandedByteAnalysis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneUnorderedSet_const_Operation_ptr::dtor(&raw mut (*this).visited_); }

    pub const kMaxNumOperations: i32 = 300;

    pub const kMaxPassThruDepth: u8 = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DemandedByteAnalysis_DemandState {
    pub bytes: DemandedBytes,
    pub pass_thru_depth: u8,
}

pub static DemandedByteAnalysis_unary_low_half_ops: rt::Const<array_Kind_10> = rt::Const::new(array_Kind_10 {
    __elems_: [
        simd128_unary_op_kind::kI16x8SConvertI8x16Low,
        simd128_unary_op_kind::kI16x8UConvertI8x16Low,
        simd128_unary_op_kind::kI32x4SConvertI16x8Low,
        simd128_unary_op_kind::kI32x4UConvertI16x8Low,
        simd128_unary_op_kind::kI64x2SConvertI32x4Low,
        simd128_unary_op_kind::kI64x2UConvertI32x4Low,
        simd128_unary_op_kind::kF32x4PromoteLowF16x8,
        simd128_unary_op_kind::kF64x2PromoteLowF32x4,
        simd128_unary_op_kind::kF64x2ConvertLowI32x4S,
        simd128_unary_op_kind::kF64x2ConvertLowI32x4U,
    ],
});

pub static DemandedByteAnalysis_binary_low_half_ops: rt::Const<array_Kind_6> = rt::Const::new(array_Kind_6 {
    __elems_: [
        simd128_binop_op_kind::kI16x8ExtMulLowI8x16S,
        simd128_binop_op_kind::kI16x8ExtMulLowI8x16U,
        simd128_binop_op_kind::kI32x4ExtMulLowI16x8S,
        simd128_binop_op_kind::kI32x4ExtMulLowI16x8U,
        simd128_binop_op_kind::kI64x2ExtMulLowI32x4S,
        simd128_binop_op_kind::kI64x2ExtMulLowI32x4U,
    ],
});

impl DemandedByteAnalysis {
    #[inline]
    pub unsafe fn IsUnaryLowHalfOp(kind: Simd128UnaryOp_Kind) -> bool {
        !__Cr_op_eq___wrap_iter_const_Kind_ptr_ref___wrap_iter_cons_1f363(
            __Cr_find___wrap_iter_const_Kind_ptr_Kind___wrap_iter_const_Kind_ptr___wrap_iter_const_Ki_347b5(
                array_Kind_10::begin(DemandedByteAnalysis_unary_low_half_ops.p()),
                array_Kind_10::end(DemandedByteAnalysis_unary_low_half_ops.p()),
                kind,
            ),
            array_Kind_10::end(DemandedByteAnalysis_unary_low_half_ops.p()),
        )
    }

    #[inline]
    pub unsafe fn IsBinaryLowHalfOp(kind: Simd128BinopOp_Kind) -> bool {
        !__Cr_op_eq___wrap_iter_const_Kind_ptr_ref___wrap_iter_cons_6ab71(
            __Cr_find___wrap_iter_const_Kind_ptr_Kind___wrap_iter_const_Kind_ptr___wrap_iter_const_Ki_15089(
                array_Kind_6::begin(DemandedByteAnalysis_binary_low_half_ops.p()),
                array_Kind_6::end(DemandedByteAnalysis_binary_low_half_ops.p()),
                kind,
            ),
            array_Kind_6::end(DemandedByteAnalysis_binary_low_half_ops.p()),
        )
    }

    #[inline]
    pub unsafe fn IsUnaryPassThruOp(kind: Simd128UnaryOp_Kind) -> bool {
        FlagValues::future_wasm_simd_opt.to_bool() && Simd128UnaryOp::IsLaneWise(kind)
    }

    #[inline]
    pub unsafe fn IsBinaryPassThruOp(kind: Simd128BinopOp_Kind) -> bool {
        FlagValues::future_wasm_simd_opt.to_bool() && Simd128BinopOp::IsLaneWise(kind)
    }

    #[inline]
    pub unsafe fn IsShiftPassThruOp(kind: Simd128ShiftOp_Kind) -> bool {
        FlagValues::future_wasm_simd_opt.to_bool() && Simd128ShiftOp::IsLaneWise(kind)
    }

    #[inline]
    pub unsafe fn IsTernaryPassThruOp(kind: Simd128TernaryOp_Kind) -> bool {
        FlagValues::future_wasm_simd_opt.to_bool() && Simd128TernaryOp::IsLaneWise(kind)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, phase_zone: *mut Zone, input_graph: *const Graph) {
        (*this).phase_zone_ = phase_zone;
        (*this).input_graph_ = input_graph;
        (*this).demanded_bytes_ = ZoneVector_37e7::new((*this).phase_zone_);
        (*this).to_revisit_ = ZoneVector_MultiUserBits::new((*this).phase_zone_);
        ZoneUnorderedSet_const_Operation_ptr::ctor(&raw mut (*this).visited_, (*this).phase_zone_, 0);
        (*this).demanded_limit_reached_ = false;
        (*this).revisit_limit_reached_ = false;
    }

    #[inline]
    pub unsafe fn Add_DemandedBytes(this: *mut Self, node: OpIndex, demanded: DemandedBytes) {
        Self::Add(this, node, DemandedByteAnalysis_DemandState { bytes: demanded, pass_thru_depth: 0 });
    }

    #[inline]
    pub unsafe fn RecordOp_DemandedBytes(this: *mut Self, op: *const Operation, demanded: DemandedBytes) {
        Self::RecordOp(this, op, DemandedByteAnalysis_DemandState { bytes: demanded, pass_thru_depth: 0 });
    }

    #[inline]
    pub unsafe fn AddOp_Simd128UnaryOp_ref_DemandedBytes(
        this: *mut Self,
        op: *const Simd128UnaryOp,
        demanded: DemandedBytes,
    ) {
        Self::AddOp_Simd128UnaryOp_ref_DemandState(
            this,
            op,
            DemandedByteAnalysis_DemandState { bytes: demanded, pass_thru_depth: 0 },
        );
    }

    #[inline]
    pub unsafe fn AddOp_DemandedBytes(this: *mut Self, op: *const Simd128BinopOp, demanded: DemandedBytes) {
        Self::AddOp(this, op, DemandedByteAnalysis_DemandState { bytes: demanded, pass_thru_depth: 0 });
    }

    #[inline]
    pub unsafe fn AddOp_Simd128ExtractLaneOp_ref_DemandedBytes(
        this: *mut Self,
        op: *const Simd128ExtractLaneOp,
        demanded: DemandedBytes,
    ) {
        Self::AddOp_Simd128ExtractLaneOp_ref_DemandState(
            this,
            op,
            DemandedByteAnalysis_DemandState { bytes: demanded, pass_thru_depth: 0 },
        );
    }

    #[inline]
    pub unsafe fn AddOp_Simd128LaneMemoryOp_ref_DemandedBytes(
        this: *mut Self,
        op: *const Simd128LaneMemoryOp,
        demanded: DemandedBytes,
    ) {
        Self::AddOp_Simd128LaneMemoryOp_ref_DemandState(
            this,
            op,
            DemandedByteAnalysis_DemandState { bytes: demanded, pass_thru_depth: 0 },
        );
    }

    #[inline]
    pub unsafe fn demanded_bytes(this: *const Self) -> *const ZoneVector_37e7 { &raw const (*this).demanded_bytes_ }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).input_graph_ }

    #[inline]
    pub unsafe fn Visited(this: *const Self, op: *const Operation) -> bool {
        unordered_set_2766::count(&raw const (*this).visited_.base, &raw const op) != 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DemandedByteAnalysis_MultiUserBits {
    pub op_: *const Operation,
    pub demand_: DemandedByteAnalysis_DemandState,
    pub num_users_: u32,
}

impl DemandedByteAnalysis_MultiUserBits {
    #[inline]
    pub unsafe fn new(op: *const Operation, demand: DemandedByteAnalysis_DemandState, num_users: u32) -> Self {
        Self { op_: op, demand_: demand, num_users_: num_users }
    }

    #[inline]
    pub unsafe fn op(self) -> *const Operation { self.op_ }

    #[inline]
    pub unsafe fn demand(self) -> DemandedByteAnalysis_DemandState { self.demand_ }

    #[inline]
    pub unsafe fn num_users(self) -> u32 { self.num_users_ }

    #[inline]
    pub unsafe fn Add(this: *mut Self, demand: DemandedByteAnalysis_DemandState) {
        DemandedBytes::Max(&raw mut (*this).demand_.bytes, demand.bytes);
        (*this).demand_.pass_thru_depth = (*this).demand_.pass_thru_depth.max(demand.pass_thru_depth);
        (*this).num_users_ = (*this).num_users_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn FoundAllUsers(self) -> bool {
        !(*self.op()).saturated_use_count.IsSaturated() && (*self.op()).saturated_use_count.Is(self.num_users() as i32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleAnalyzer {
    pub phase_zone_: *mut Zone,
    pub input_graph_: *const Graph,
    pub demanded_byte_analysis_: DemandedByteAnalysis,
    pub use_map_: *mut Simd128UseMap,
    pub shuffles_to_shift_: SmallZoneVector_ShuffleWindow_8,
    pub shuffles_to_read_shifted_: SmallZoneVector_ShuffleWindow_8,
    pub load_lane_candidates_: ZoneUnorderedMap_const_LoadOp_ptr_f9fd,
    pub load_lanes_: ZoneUnorderedMap_909e,
    pub even_64x2_shuffles_: SmallZoneVector_const_Simd128ShuffleOp_ptr_8,
    pub odd_64x2_shuffles_: SmallZoneVector_const_Simd128ShuffleOp_ptr_8,
    pub even_32x4_shuffles_: SmallZoneVector_const_Simd128ShuffleOp_ptr_8,
    pub odd_32x4_shuffles_: SmallZoneVector_const_Simd128ShuffleOp_ptr_8,
    pub even_16x8_shuffles_: SmallZoneVector_const_Simd128ShuffleOp_ptr_8,
    pub odd_16x8_shuffles_: SmallZoneVector_const_Simd128ShuffleOp_ptr_8,
    pub even_8x16_shuffles_: SmallZoneVector_const_Simd128ShuffleOp_ptr_8,
    pub odd_8x16_shuffles_: SmallZoneVector_const_Simd128ShuffleOp_ptr_8,
    pub deinterleave_load_candidates_: SmallVector_DeinterleaveLoadCandidate_8,
    pub dot_candidate_nodes_: ZoneUnorderedSet_OpIndex,
    pub dot_candidates_: SmallVector_DotCandidate_4,
    pub narrow_shuffle_candidates_: SmallVector_NarrowShuffleCandidate_4,
}

impl rt::Destroy for WasmShuffleAnalyzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmShuffleAnalyzer) { WasmShuffleAnalyzer::dtor(this) }
}

impl WasmShuffleAnalyzer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SmallVector_NarrowShuffleCandidate_4::dtor(&raw mut (*this).narrow_shuffle_candidates_);
        SmallVector_DotCandidate_4::dtor(&raw mut (*this).dot_candidates_);
        ZoneUnorderedSet_OpIndex::dtor(&raw mut (*this).dot_candidate_nodes_);
        SmallVector_DeinterleaveLoadCandidate_8::dtor(&raw mut (*this).deinterleave_load_candidates_);
        ZoneUnorderedMap_909e::dtor(&raw mut (*this).load_lanes_);
        ZoneUnorderedMap_const_LoadOp_ptr_f9fd::dtor(&raw mut (*this).load_lane_candidates_);
        DemandedByteAnalysis::dtor(&raw mut (*this).demanded_byte_analysis_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleAnalyzer_DeinterleaveLoadCandidate {
    pub kind: Simd128LoadPairDeinterleaveOp_Kind,
    pub left: *const LoadOp,
    pub right: *const LoadOp,
    pub even_shfop: *const Simd128ShuffleOp,
    pub odd_shfop: *const Simd128ShuffleOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleAnalyzer_NarrowShuffleCandidate {
    pub narrow: OpIndex,
    pub left: OpIndex,
    pub right: OpIndex,
    pub shuffle: array_u8_16,
}

// To represent a shuffle that has one, or more, shuffles as inputs, or a
// shuffle that is used by another shuffle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleAnalyzer_ShuffleWindow {
    pub shuffle_: *const Simd128ShuffleOp,
    pub begin_index_: u8,
    pub demanded_: DemandedBytes,
}

impl WasmShuffleAnalyzer_ShuffleWindow {
    #[inline]
    pub unsafe fn new(shuffle: *const Simd128ShuffleOp, begin_index: u8, demanded: DemandedBytes) -> Self {
        Self { shuffle_: shuffle, begin_index_: begin_index, demanded_: demanded }
    }

    // Calculate DemandedBytes of the input from the span of indices that
    // this shuffle uses.
    #[inline]
    pub unsafe fn InputDemanded(self) -> DemandedBytes {
        let input_msb = *max_element_const_u8_ptr(self.begin(), self.end());
        let span: u8 = input_msb.wrapping_sub(self.LowestInputByte()).wrapping_add(1);
        DemandedBytes::LowFromTotalBytes(span)
    }

    // Demanded bytes of shuffle.
    #[inline]
    pub unsafe fn OutputDemanded(self) -> DemandedBytes { self.demanded_ }

    // If LSB used byte of the input isn't 0 or 16, which would be the LSB of
    // the left or right input, then the input shuffle will need to be shifted
    // left.
    #[inline]
    pub unsafe fn InputRequiresShift(self) -> bool { self.LowestInputByte() as i32 % kSimd128Size != 0 }

    #[inline]
    pub unsafe fn ReadShifted(self, shuffle: *mut array_u8_16) {
        let base = if self.LowestInputByte() as i32 >= kSimd128Size { kSimd128Size } else { 0i32 } as u8;
        let input_lsb: u8 = self.LowestInputByte();
        transform_const_u8_ptr_73bb(
            self.begin(),
            self.end(),
            array_u8_16::begin(shuffle).op_add(self.begin_index() as isize),
            WasmShuffleAnalyzer_ShuffleWindow_ReadShifted_Lambda {
                base: &raw const base,
                input_lsb: &raw const input_lsb,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleAnalyzer_ShuffleWindow_ReadShifted_Lambda {
    pub base: *const u8,
    pub input_lsb: *const u8,
}

impl WasmShuffleAnalyzer_ShuffleWindow_ReadShifted_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, original: u8) -> i32 {
        (*(*this).base as i32).wrapping_add(original as i32).wrapping_sub(*(*this).input_lsb as i32)
    }
}

impl WasmShuffleAnalyzer_ShuffleWindow {
    #[inline]
    pub unsafe fn Shift(self, shuffle: *mut array_u8_16) {
        copy_n_4986(
            array_u8_16::begin(shuffle).op_add(self.begin_index() as isize),
            self.OutputDemanded().bytes(),
            array_u8_16::begin(shuffle),
        );
    }

    // The least-significant byte of the input which is used by the shuffle, in
    // the inclusive range: 0-31.
    #[inline]
    pub unsafe fn LowestInputByte(self) -> u8 { *min_element_const_u8_ptr(self.begin(), self.end()) }

    // Pointer to the beginning of the window.
    #[inline]
    pub unsafe fn begin(self) -> *const u8 {
        array_u8_16::data_const(&raw const (*self.shuffle_).shuffle).offset(self.begin_index() as isize)
    }

    // Pointer to the past-the-end element of the window.
    #[inline]
    pub unsafe fn end(self) -> *const u8 {
        if (self.begin_index() as i32).wrapping_add(self.OutputDemanded().bytes() as i32) >= kSimd128Size {
            return array_u8_16::data_const(&raw const (*self.shuffle()).shuffle).offset(kSimd128Size as isize);
        }
        self.begin().offset(self.OutputDemanded().bytes() as isize)
    }

    // The index into the shuffle byte array.
    #[inline]
    pub unsafe fn begin_index(self) -> u8 { self.begin_index_ }

    #[inline]
    pub unsafe fn shuffle(self) -> *const Simd128ShuffleOp { self.shuffle_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleAnalyzer_DotCandidate {
    pub dot: OpIndex,
    pub left: OpIndex,
    pub right: OpIndex,
}

// Represents one candidate dot-product reduction rooted at an
// I32x4AddReduce. The search walks backwards through a tree of I32x4Add,
// Phi, and I32x4DotI8x16S operations, collecting dots whose generated input
// shuffles can be removed. For each discovered Dot we may remove the input
// shuffles, which are introduced in the machine-optimization-reducer, because
// we know that we have a partial sum and each addition can be performed in
// any lane.
//
// The use map is intentionally not needed during the backwards search. It is
// created lazily only after the cheap search finds at least one dot, and is
// then used to prove that all live uses of the discovered add/Phi/dot nodes
// stay inside the reduction, except for I32x4AddReduce users.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleAnalyzer_Reduction {
    pub input_graph_: *const Graph,
    // The set of I32x4DotI8x16S operations that we've previously discovered
    // in a different search.
    pub existing_dot_candidates_: *const ZoneUnorderedSet_OpIndex,
    pub phase_zone_: *mut Zone,
    // All the operations that we've discovered during the search.
    pub visited_: ZoneUnorderedSet_OpIndex,
    // All the operations that are considered a part of the reduction, which
    // are: I32x4Add, I32x4DotI8x16S and Phis.
    pub nodes_: ZoneUnorderedSet_OpIndex,
    // The list of candidates that this search discovers.
    pub dot_candidates_: SmallVector_DotCandidate_2,
}

pub type WasmShuffleAnalyzer_Reduction_SearchResult = i32;
pub mod wasm_shuffle_analyzer_reduction_search_result {
    pub const kContinue: i32 = 0;
    pub const kAbort: i32 = 1;
}

impl WasmShuffleAnalyzer_Reduction {
    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).input_graph_ }
}

impl WasmShuffleAnalyzer {
    #[inline]
    pub unsafe fn GetDotCandidate(this: *mut Self, node: OpIndex) -> optional_DotCandidate {
        for candidate in rt::each(
            SmallVector_DotCandidate_4::begin(&raw mut (*this).dot_candidates_),
            SmallVector_DotCandidate_4::end(&raw mut (*this).dot_candidates_),
        ) {
            if (*candidate).dot.op_eq(node) {
                return optional_DotCandidate::new_DotCandidate_ref_0(*candidate);
            }
        }
        optional_DotCandidate::new()
    }

    #[inline]
    pub unsafe fn GetNarrowShuffleCandidate(this: *const Self, node: OpIndex) -> optional_NarrowShuffleCandidate {
        for candidate in rt::each(
            SmallVector_NarrowShuffleCandidate_4::begin(&raw const (*this).narrow_shuffle_candidates_),
            SmallVector_NarrowShuffleCandidate_4::end(&raw const (*this).narrow_shuffle_candidates_),
        ) {
            if (*candidate).narrow.op_eq(node) {
                return optional_NarrowShuffleCandidate::new_NarrowShuffleCandidate_ref_0(candidate);
            }
        }
        optional_NarrowShuffleCandidate::new()
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, phase_zone: *mut Zone, input_graph: *const Graph) {
        (*this).phase_zone_ = phase_zone;
        (*this).input_graph_ = input_graph;
        DemandedByteAnalysis::ctor(&raw mut (*this).demanded_byte_analysis_, (*this).phase_zone_, (*this).input_graph_);
        (*this).use_map_ = std::ptr::null_mut::<Simd128UseMap>();
        SmallZoneVector_ShuffleWindow_8::ctor(&raw mut (*this).shuffles_to_shift_, (*this).phase_zone_);
        SmallZoneVector_ShuffleWindow_8::ctor(&raw mut (*this).shuffles_to_read_shifted_, (*this).phase_zone_);
        ZoneUnorderedMap_const_LoadOp_ptr_f9fd::ctor(&raw mut (*this).load_lane_candidates_, (*this).phase_zone_, 0);
        ZoneUnorderedMap_909e::ctor(&raw mut (*this).load_lanes_, (*this).phase_zone_, 0);
        SmallZoneVector_const_Simd128ShuffleOp_ptr_8::ctor(&raw mut (*this).even_64x2_shuffles_, (*this).phase_zone_);
        SmallZoneVector_const_Simd128ShuffleOp_ptr_8::ctor(&raw mut (*this).odd_64x2_shuffles_, (*this).phase_zone_);
        SmallZoneVector_const_Simd128ShuffleOp_ptr_8::ctor(&raw mut (*this).even_32x4_shuffles_, (*this).phase_zone_);
        SmallZoneVector_const_Simd128ShuffleOp_ptr_8::ctor(&raw mut (*this).odd_32x4_shuffles_, (*this).phase_zone_);
        SmallZoneVector_const_Simd128ShuffleOp_ptr_8::ctor(&raw mut (*this).even_16x8_shuffles_, (*this).phase_zone_);
        SmallZoneVector_const_Simd128ShuffleOp_ptr_8::ctor(&raw mut (*this).odd_16x8_shuffles_, (*this).phase_zone_);
        SmallZoneVector_const_Simd128ShuffleOp_ptr_8::ctor(&raw mut (*this).even_8x16_shuffles_, (*this).phase_zone_);
        SmallZoneVector_const_Simd128ShuffleOp_ptr_8::ctor(&raw mut (*this).odd_8x16_shuffles_, (*this).phase_zone_);
        SmallVector_DeinterleaveLoadCandidate_8::ctor(&raw mut (*this).deinterleave_load_candidates_);
        ZoneUnorderedSet_OpIndex::ctor(&raw mut (*this).dot_candidate_nodes_, (*this).phase_zone_, 0);
        SmallVector_DotCandidate_4::ctor(&raw mut (*this).dot_candidates_);
        SmallVector_NarrowShuffleCandidate_4::ctor(&raw mut (*this).narrow_shuffle_candidates_);
    }

    #[inline]
    pub unsafe fn ShouldReduce(this: *const Self) -> bool {
        !ZoneVector_37e7::empty(DemandedByteAnalysis::demanded_bytes(&raw const (*this).demanded_byte_analysis_))
            || !SmallVector_DotCandidate_4::empty(&raw const (*this).dot_candidates_)
            || !SmallVector_NarrowShuffleCandidate_4::empty(&raw const (*this).narrow_shuffle_candidates_)
            || !SmallVector_DeinterleaveLoadCandidate_8::empty(&raw const (*this).deinterleave_load_candidates_)
            || !unordered_map_const_LoadOp_ptr_bb07::empty(&raw const (*this).load_lane_candidates_.base)
            || !SmallVector_ShuffleWindow_8_c37c::empty(&raw const (*this).shuffles_to_read_shifted_.base)
            || !SmallVector_ShuffleWindow_8_c37c::empty(&raw const (*this).shuffles_to_shift_.base)
    }

    #[inline]
    pub unsafe fn ops_to_reduce(this: *const Self) -> *const ZoneVector_37e7 {
        DemandedByteAnalysis::demanded_bytes(&raw const (*this).demanded_byte_analysis_)
    }

    #[inline]
    pub unsafe fn GetDemandedBytes(this: *const Self, op: *const Operation) -> DemandedBytes {
        let range_1: *const ZoneVector_37e7 = Self::ops_to_reduce(this);
        for at_1 in rt::each(ZoneVector_37e7::begin(range_1), ZoneVector_37e7::end(range_1)) {
            let parts: *const pair_e1c0 = at_1;
            let narrow_op: *const *const Operation = get_0_f075(parts);
            let bytes: *const DemandedBytes = get_1_ad7f(parts);
            if op == *narrow_op {
                return *bytes;
            }
        }
        DemandedBytes::All()
    }

    #[inline]
    pub unsafe fn AddLoadLaneCandidate(this: *mut Self, load: *const LoadOp, replace: *const Simd128ReplaceLaneOp) {
        *unordered_map_const_LoadOp_ptr_bb07::op_index(&raw mut (*this).load_lane_candidates_.base, &raw const load) =
            replace;
    }

    #[inline]
    pub unsafe fn IsLoadLaneCandidate(this: *mut Self, op: *const LoadOp) -> optional_const_Simd128ReplaceLaneOp_ptr {
        let it = unordered_map_const_LoadOp_ptr_bb07::find(&raw mut (*this).load_lane_candidates_.base, &{ op });
        if !op_eq___hash_map_iterator_3ef5_ref(
            it,
            unordered_map_const_LoadOp_ptr_bb07::end(&raw mut (*this).load_lane_candidates_.base),
        ) {
            return optional_const_Simd128ReplaceLaneOp_ptr::new_Simd128ReplaceLaneOp_ptr_ref_0(
                (*it.op_arrow()).second,
            );
        }
        optional_const_Simd128ReplaceLaneOp_ptr::new()
    }

    #[inline]
    pub unsafe fn GetMergedLoadReplaceLane(this: *mut Self, op: *const Simd128ReplaceLaneOp) -> optional_OpIndex {
        let it = unordered_map_ab8d::find(&raw mut (*this).load_lanes_.base, &{ op });
        if !op_eq___hash_map_iterator_4f70_ref(it, unordered_map_ab8d::end(&raw mut (*this).load_lanes_.base)) {
            return optional_OpIndex::new_OpIndex_ref_0((*it.op_arrow()).second);
        }
        optional_OpIndex::new()
    }

    #[inline]
    pub unsafe fn RecordLoadLane(this: *mut Self, replace: *const Simd128ReplaceLaneOp, load_lane: OpIndex) {
        *unordered_map_ab8d::op_index(&raw mut (*this).load_lanes_.base, &raw const replace) = load_lane;
    }

    #[inline]
    pub unsafe fn FindShiftWindow(
        this: *const Self,
        shuffle: *const Simd128ShuffleOp,
    ) -> *const WasmShuffleAnalyzer_ShuffleWindow {
        for window in rt::each(
            SmallVector_ShuffleWindow_8_c37c::begin(&raw const (*this).shuffles_to_shift_.base),
            SmallVector_ShuffleWindow_8_c37c::end(&raw const (*this).shuffles_to_shift_.base),
        ) {
            if (*window).shuffle() == shuffle {
                return window;
            }
        }
        std::ptr::null::<WasmShuffleAnalyzer_ShuffleWindow>()
    }

    #[inline]
    pub unsafe fn IsShuffleToShift(this: *const Self, shuffle: *const Simd128ShuffleOp) -> bool {
        !Self::FindShiftWindow(this, shuffle).is_null()
    }

    #[inline]
    pub unsafe fn shuffles_to_shift(this: *const Self) -> *const SmallZoneVector_ShuffleWindow_8 {
        &raw const (*this).shuffles_to_shift_
    }

    #[inline]
    pub unsafe fn shuffles_to_read_shifted(ret: *mut SmallZoneVector_ShuffleWindow_8, this: *const Self) {
        SmallZoneVector_ShuffleWindow_8::ctor_SmallZoneVector_ShuffleWindow_8_ref(
            ret,
            &raw const (*this).shuffles_to_read_shifted_,
        );
    }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).input_graph_ }

    #[inline]
    pub unsafe fn GetOtherShuffleUser(
        this: *const Self,
        left: *const LoadOp,
        right: *const LoadOp,
        shuffles: *const SmallZoneVector_const_Simd128ShuffleOp_ptr_8,
    ) -> optional_const_Simd128ShuffleOp_ptr {
        for shuffle in rt::values(
            SmallVector_ab9d::begin(shuffles as *const SmallVector_ab9d),
            SmallVector_ab9d::end(shuffles as *const SmallVector_ab9d),
        ) {
            let shuffle_left: *const LoadOp = Operation::Cast_LoadOp_const(Graph::Get_const(
                Self::input_graph(this),
                Simd128ShuffleOp::left(shuffle).base,
            ));
            let shuffle_right: *const LoadOp = Operation::Cast_LoadOp_const(Graph::Get_const(
                Self::input_graph(this),
                Simd128ShuffleOp::right(shuffle).base,
            ));
            if shuffle_left == left && shuffle_right == right {
                return optional_const_Simd128ShuffleOp_ptr::new_const_Simd128ShuffleOp_ptr_0(shuffle);
            }
        }
        optional_const_Simd128ShuffleOp_ptr::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleReducer_c6d1 {
    pub base: EmitProjectionReducer_44f1,
    pub analyzer_: *mut WasmShuffleAnalyzer,
    pub combined_loads_: SmallVector_DeinterleaveLoad_8,
    pub deinterleave_load_shuffles_: SmallVector_DeinterleaveLoadShuffle_8,
}

impl WasmShuffleReducer_c6d1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_44f1::ctor(this as *mut EmitProjectionReducer_44f1);
        (*this).analyzer_ = std::ptr::null_mut::<WasmShuffleAnalyzer>();
        SmallVector_DeinterleaveLoad_8::ctor(&raw mut (*this).combined_loads_);
        SmallVector_DeinterleaveLoadShuffle_8::ctor(&raw mut (*this).deinterleave_load_shuffles_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SmallVector_DeinterleaveLoadShuffle_8::dtor(&raw mut (*this).deinterleave_load_shuffles_);
        SmallVector_DeinterleaveLoad_8::dtor(&raw mut (*this).combined_loads_);
        EmitProjectionReducer_44f1::dtor(this as *mut EmitProjectionReducer_44f1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle {
    pub shuffle: *const Simd128ShuffleOp,
    pub og_index: OpIndex,
    pub result_index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleReducer_c6d1_DeinterleaveLoad {
    pub load: *const LoadOp,
    pub og_index: OpIndex,
}

impl WasmShuffleReducer_c6d1 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_WasmShuffleReducer {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_WasmShuffleReducer
    }

    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        let data = Assembler_GraphVisitor_WasmShuffleReducer::data(Self::Asm(this));
        if PipelineData::has_wasm_shuffle_analyzer(data) {
            (*this).analyzer_ = PipelineData::wasm_shuffle_analyzer(data);
        } else {
            let mut phase_zone = Assembler_GraphVisitor_WasmShuffleReducer::phase_zone(Self::Asm(this));
            (*this).analyzer_ = Zone::New_db55(
                phase_zone,
                &raw mut phase_zone,
                Assembler_GraphVisitor_WasmShuffleReducer::input_graph(Self::Asm(this)),
            );
            WasmShuffleAnalyzer::Run((*this).analyzer_);
        }
    }

    #[inline]
    pub unsafe fn ReduceInputGraphSimd128Binop(
        this: *mut Self,
        ig_index: OpIndex,
        binop: *const Simd128BinopOp,
    ) -> OpIndex {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut maybe_dot = WasmShuffleAnalyzer::GetDotCandidate((*this).analyzer_, ig_index);
            if maybe_dot.to_bool() {
                return AssemblerOpInterface_e891::Simd128Binop(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base,
                    V_Simd128::new_OpIndex(GraphVisitor_1be8::MapToNewGraph_0(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8,
                        (*optional_DotCandidate::op_arrow(&raw mut maybe_dot)).left,
                        -1,
                    )),
                    V_Simd128::new_OpIndex(GraphVisitor_1be8::MapToNewGraph_0(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8,
                        (*optional_DotCandidate::op_arrow(&raw mut maybe_dot)).right,
                        -1,
                    )),
                    simd128_binop_op_kind::kI32x4DotI8x16S,
                )
                .base;
            }
            let maybe_shuffle = WasmShuffleAnalyzer::GetNarrowShuffleCandidate((*this).analyzer_, ig_index);
            if optional_NarrowShuffleCandidate::to_bool(&raw const maybe_shuffle) {
                return AssemblerOpInterface_e891::Simd128Shuffle_array_u8_16_ref(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base,
                    V_Simd128::new_OpIndex(GraphVisitor_1be8::MapToNewGraph_0(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8,
                        (*optional_NarrowShuffleCandidate::op_arrow(&raw const maybe_shuffle)).left,
                        -1,
                    )),
                    V_Simd128::new_OpIndex(GraphVisitor_1be8::MapToNewGraph_0(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8,
                        (*optional_NarrowShuffleCandidate::op_arrow(&raw const maybe_shuffle)).right,
                        -1,
                    )),
                    simd128_shuffle_op_kind::kI8x16,
                    (*optional_NarrowShuffleCandidate::op_arrow(&raw const maybe_shuffle)).shuffle,
                )
                .base;
            }
        }
        UniformReducerAdapter_c9da::ReduceInputGraphSimd128Binop(
            this as *mut UniformReducerAdapter_c9da,
            ig_index,
            binop,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphSimd128ReplaceLane(
        this: *mut Self,
        ig_index: OpIndex,
        replace_lane: *const Simd128ReplaceLaneOp,
    ) -> OpIndex {
        if !ShouldSkipOptimizationStep() {
            let mut load_lane = WasmShuffleAnalyzer::GetMergedLoadReplaceLane((*this).analyzer_, replace_lane);
            if load_lane.to_bool() {
                return *optional_OpIndex::value(&raw mut load_lane);
            }
        }
        UniformReducerAdapter_c9da::ReduceInputGraphSimd128ReplaceLane(
            this as *mut UniformReducerAdapter_c9da,
            ig_index,
            replace_lane,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphLoad(this: *mut Self, ig_index: OpIndex, load: *const LoadOp) -> OpIndex {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut maybe_replace_lane = WasmShuffleAnalyzer::IsLoadLaneCandidate((*this).analyzer_, load);
            if maybe_replace_lane.to_bool() {
                let replace_lane = *optional_const_Simd128ReplaceLaneOp_ptr::value(&raw mut maybe_replace_lane);
                let og_into = GraphVisitor_1be8::MapToNewGraph_1_Simd128(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8,
                    Simd128ReplaceLaneOp::into(replace_lane),
                    -1,
                )
                .base;
                if og_into.valid() {
                    let base = V_Word64::new_OpIndex(GraphVisitor_1be8::MapToNewGraph_0(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8,
                        LoadOp::base(load),
                        -1,
                    ));
                    let mut index = V_Word64::new();
                    if LoadOp::index(load).has_value() {
                        index = V_Word64::new_OpIndex(GraphVisitor_1be8::MapToNewGraph_0(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8,
                            LoadOp::index(load).value(),
                            -1,
                        ));
                        if (*load).offset != 0 {
                            index = AssemblerOpInterface_e891::WordPtrAdd(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base,
                                ConstOrV_Word64_usize::new_Word64(index),
                                ConstOrV_Word64_usize::new((*load).offset as usize),
                            );
                        }
                    } else {
                        index = AssemblerOpInterface_e891::IntPtrConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base,
                            (*load).offset as isize,
                        );
                    }
                    let lane_kind = Simd128LaneMemoryOp::LaneKindFromBytes((*load).loaded_rep.SizeInBytes());
                    let load_lane = AssemblerOpInterface_e891::Simd128LaneMemory(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base,
                        base,
                        index,
                        V_Simd128::new_OpIndex(og_into),
                        simd128_lane_memory_op_mode::kLoad,
                        (*load).kind,
                        lane_kind,
                        (*replace_lane).lane,
                        0,
                    );
                    WasmShuffleAnalyzer::RecordLoadLane((*this).analyzer_, replace_lane, load_lane);
                    return load_lane;
                }
            }
        }
        UniformReducerAdapter_c9da::ReduceInputGraphLoad(this as *mut UniformReducerAdapter_c9da, ig_index, load)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphSimd128Shuffle(
        this: *mut Self,
        ig_index: OpIndex,
        shuffle: *const Simd128ShuffleOp,
    ) -> OpIndex {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if (*shuffle).kind != simd128_shuffle_op_kind::kI8x16 {
                break 'no_change;
            }
            let og_left = GraphVisitor_1be8::MapToNewGraph_0_Simd128(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8,
                Simd128ShuffleOp::left(shuffle),
                -1,
            );
            let og_right = GraphVisitor_1be8::MapToNewGraph_0_Simd128(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8,
                Simd128ShuffleOp::right(shuffle),
                -1,
            );
            let mut shuffle_bytes = array_u8_16 { __elems_: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] };
            copy_c2e0(
                array_u8_16::begin_const(&raw const (*shuffle).shuffle),
                array_u8_16::end_const(&raw const (*shuffle).shuffle),
                array_u8_16::begin(&raw mut shuffle_bytes),
            );
            let demanded_bytes =
                WasmShuffleAnalyzer::GetDemandedBytes((*this).analyzer_, &raw const (*shuffle).base.base.base);
            let mut emit_new_shuffle: bool = !demanded_bytes.IsLow(kSimd128Size as u8);
            // For the shuffles that have shifted shuffles as operands, we need to
            // update the shuffle to read from the LSBs.
            {
                rt::local!(range_1, SmallZoneVector_ShuffleWindow_8);
                WasmShuffleAnalyzer::shuffles_to_read_shifted(range_1, (*this).analyzer_);
                for shuffle_window in rt::each(
                    SmallVector_ShuffleWindow_8_c37c::begin(range_1 as *const SmallVector_ShuffleWindow_8_c37c),
                    SmallVector_ShuffleWindow_8_c37c::end(range_1 as *const SmallVector_ShuffleWindow_8_c37c),
                ) {
                    if (*shuffle_window).shuffle() == shuffle {
                        // Update the shuffle bytes to read the shifted input.
                        (*shuffle_window).ReadShifted(&raw mut shuffle_bytes);
                        emit_new_shuffle = true;
                    }
                }
            }
            // For 'shifted' shuffles, the ones that are operands to other shuffles,
            // we move the demanded elements into the LSBs. This must happen after
            // updating reads from shifted inputs, because a shuffle can itself be both
            // the output shuffle of an inner shuffle-of-shuffle reduction and the input
            // shuffle of an outer one.
            let range_2: *const SmallZoneVector_ShuffleWindow_8 =
                WasmShuffleAnalyzer::shuffles_to_shift((*this).analyzer_);
            for shuffle_window in rt::each(
                SmallVector_ShuffleWindow_8_c37c::begin(range_2 as *const SmallVector_ShuffleWindow_8_c37c),
                SmallVector_ShuffleWindow_8_c37c::end(range_2 as *const SmallVector_ShuffleWindow_8_c37c),
            ) {
                if (*shuffle_window).shuffle() == shuffle {
                    (*shuffle_window).Shift(&raw mut shuffle_bytes);
                    emit_new_shuffle = true;
                }
            }
            if emit_new_shuffle {
                return AssemblerOpInterface_e891::Simd128Shuffle(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base,
                    og_left,
                    og_right,
                    demanded_bytes.GetShuffleKind(),
                    array_u8_16::data(&raw mut shuffle_bytes),
                )
                .base;
            }
        }
        UniformReducerAdapter_c9da::ReduceInputGraphSimd128Shuffle(
            this as *mut UniformReducerAdapter_c9da,
            ig_index,
            shuffle,
        )
    }
}
