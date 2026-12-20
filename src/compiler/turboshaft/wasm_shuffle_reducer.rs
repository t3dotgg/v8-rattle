// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-shuffle-reducer.cc, src/compiler/turboshaft/wasm-shuffle-reducer.h

use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_0edff;
use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_cd1c3;
use crate::lib::__algorithm::max_element::max_element_const_u8_ptr;
use crate::lib::__bit::bit_ceil::bit_ceil_u8;
use crate::lib::__fwd::span::dynamic_extent;
use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator___hash_node_OpIndex_void_ptr_ptr};
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::__Cr_op_eq_T_T_1f82b;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_ab8d, unordered_map_const_LoadOp_ptr_bb07};
use crate::lib::unordered_set::{unordered_set_2766, unordered_set_OpIndex_1ff8};
use crate::src::base::iterator::{base_Reversed_T_104_278d1, iterator_range};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{
    base_SmallVector_cb3a9, base_SmallVector_fb147, base_kInlineSize_b0ac7, base_kInlineSize_ff5f3,
};
use crate::src::codegen::machine_type::ElementSizeInBytes;
use crate::src::common::globals::{kSimd128HalfSize, kSimd128Size};
use crate::src::compiler::backend::simd_shuffle::{SimdShuffle, simd_shuffle_canonical_shuffle};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, Assembler_GraphVisitor_WasmShuffleReducer, EmitProjectionReducer_44f1,
    GraphEmitter_922e, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::{Graph, Graph_OpIndexIterator};
use crate::src::compiler::turboshaft::index::{BlockIndex, ConstOrV_Word64_usize, OpIndex, V, WordWithBits, op_ne};
use crate::src::compiler::turboshaft::operations::{
    CannotSwapOperations, CannotSwapTrappingLoads, LoadOp, Operation, OperationT, PhiOp, ShouldSkipOperation,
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
use crate::src::copies::lib::__algorithm::all_of::all_of___wrap_iter_const_u8_ptr_Lambda;
use crate::src::copies::lib::__algorithm::copy_n::{copy_n_4986, copy_n_aa3b};
use crate::src::copies::lib::__algorithm::min_element::min_element_const_u8_ptr;
use crate::src::copies::lib::__algorithm::none_of::none_of___wrap_iter_const_u8_ptr_Lambda;
use crate::src::copies::lib::__algorithm::transform::transform_const_u8_ptr_73bb;
use crate::src::copies::lib::__iterator::reverse_iterator::op_ne_OpIndexIterator_OpIndexIterator;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    SmallZoneVector, ZoneUnorderedMap_909e, ZoneUnorderedMap_const_LoadOp_ptr_f9fd, ZoneUnorderedSet_OpIndex,
    ZoneUnorderedSet_const_Operation_ptr, ZoneVector, ZoneVector_37e7,
};

impl DemandedByteAnalysis {
    pub unsafe fn Add(this: *mut Self, node: OpIndex, demand: DemandedByteAnalysis_DemandState) {
        let op = Graph::Get_const(Self::input_graph(this), node);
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
        unordered_set_2766::insert_Operation_ptr_ref(
            &raw mut (*this).visited_.base,
            &mut &raw const (*unop).base.base.base,
        );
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
        unordered_set_2766::insert_Operation_ptr_ref(
            &raw mut (*this).visited_.base,
            &mut &raw const (*binop).base.base.base,
        );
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
        unordered_set_2766::insert_Operation_ptr_ref(
            &raw mut (*this).visited_.base,
            &mut &raw const (*extract_op).base.base.base,
        );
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
        unordered_set_2766::insert_Operation_ptr_ref(
            &raw mut (*this).visited_.base,
            &mut &raw const (*lane_op).base.base.base,
        );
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
        unordered_set_2766::insert_Operation_ptr_ref(
            &raw mut (*this).visited_.base,
            &mut &raw const (*shiftop).base.base.base,
        );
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
        unordered_set_2766::insert_Operation_ptr_ref(
            &raw mut (*this).visited_.base,
            &mut &raw const (*ternary).base.base.base,
        );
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
        let unop = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128UnaryOp,
            { OperationT::<Simd128UnaryOp>::turboshaft_opcode_b2503 },
        >(op);
        if !unop.is_null() {
            Self::AddOp_Simd128UnaryOp_ref_DemandState(this, unop, demand);
        } else {
            let binop = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd128BinopOp,
                { OperationT::<Simd128BinopOp>::turboshaft_opcode_ec625 },
            >(op);
            if !binop.is_null() {
                Self::AddOp(this, binop, demand);
            } else {
                let shiftop = Operation::turboshaft_TryCast_const_1024_c504d::<
                    Simd128ShiftOp,
                    { OperationT::<Simd128ShiftOp>::turboshaft_opcode_0bf5b },
                >(op);
                if !shiftop.is_null() {
                    Self::AddOp_Simd128ShiftOp_ref(this, shiftop, demand);
                } else {
                    let ternary = Operation::turboshaft_TryCast_const_1024_c504d::<
                        Simd128TernaryOp,
                        { OperationT::<Simd128TernaryOp>::turboshaft_opcode_364c8 },
                    >(op);
                    if !ternary.is_null() {
                        Self::AddOp_Simd128TernaryOp_ref(this, ternary, demand);
                    } else {
                        let extract_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                            Simd128ExtractLaneOp,
                            { OperationT::<Simd128ExtractLaneOp>::turboshaft_opcode_f1368 },
                        >(op);
                        if !extract_op.is_null() {
                            Self::AddOp_Simd128ExtractLaneOp_ref_DemandState(this, extract_op, demand);
                        } else {
                            let lane_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                                Simd128LaneMemoryOp,
                                { OperationT::<Simd128LaneMemoryOp>::turboshaft_opcode_b90c7 },
                            >(op);
                            if !lane_op.is_null() {
                                Self::AddOp_Simd128LaneMemoryOp_ref_DemandState(this, lane_op, demand);
                            } else {
                                let mut shuffle = Operation::turboshaft_TryCast_const_1024_c504d::<
                                    Simd128ShuffleOp,
                                    { OperationT::<Simd128ShuffleOp>::turboshaft_opcode_d97ad },
                                >(op);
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
                                        ZoneVector_37e7::emplace_back_Simd128ShuffleOp_ptr_ref(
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

    /// For the given op, return whether we have now visited it from all of its
    /// users and so we know all of the used bytes.
    pub unsafe fn AddUserAndCheckFoundAll(
        this: *mut Self,
        op: *const Operation,
        mut demand: DemandedByteAnalysis_DemandState,
    ) -> __Cr_optional_15d95<DemandedByteAnalysis_DemandState> {
        for multi_use in rt::each(
            ZoneVector::<DemandedByteAnalysis_MultiUserBits>::begin(&raw mut (*this).to_revisit_),
            ZoneVector::<DemandedByteAnalysis_MultiUserBits>::end(&raw mut (*this).to_revisit_),
        ) {
            if (*multi_use).op() == op {
                DemandedByteAnalysis_MultiUserBits::Add(multi_use, demand);
                if (*multi_use).FoundAllUsers() {
                    // Ensure we don't visit this again from the top-level search.
                    unordered_set_2766::insert_Operation_ptr_ref(&raw mut (*this).visited_.base, &mut { op });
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
                    return __Cr_optional_15d95::<DemandedByteAnalysis_DemandState>::__Cr_new_T_389_124fd(
                        (*multi_use).demand(),
                    );
                }
                return __Cr_optional_15d95::<DemandedByteAnalysis_DemandState>::__Cr_new_0c043();
            }
        }
        if ZoneVector::<DemandedByteAnalysis_MultiUserBits>::size(&raw const (*this).to_revisit_)
            < Self::kMaxNumOperations as usize
        {
            ZoneVector::<DemandedByteAnalysis_MultiUserBits>::emplace_back_02c3(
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
        __Cr_optional_15d95::<DemandedByteAnalysis_DemandState>::__Cr_new_0c043()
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
        let unop = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128UnaryOp,
            { OperationT::<Simd128UnaryOp>::turboshaft_opcode_b2503 },
        >(op);
        if !unop.is_null() {
            Self::RecordPartialOp_Simd128UnaryOp_ref(this, unop, demand);
        } else {
            let binop = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd128BinopOp,
                { OperationT::<Simd128BinopOp>::turboshaft_opcode_ec625 },
            >(op);
            if !binop.is_null() {
                Self::RecordPartialOp_Simd128BinopOp_ref(this, binop, demand);
            } else {
                let shiftop = Operation::turboshaft_TryCast_const_1024_c504d::<
                    Simd128ShiftOp,
                    { OperationT::<Simd128ShiftOp>::turboshaft_opcode_0bf5b },
                >(op);
                if !shiftop.is_null() {
                    Self::RecordPartialOp_Simd128ShiftOp_ref(this, shiftop, demand);
                } else {
                    let ternary = Operation::turboshaft_TryCast_const_1024_c504d::<
                        Simd128TernaryOp,
                        { OperationT::<Simd128TernaryOp>::turboshaft_opcode_364c8 },
                    >(op);
                    if !ternary.is_null() {
                        Self::RecordPartialOp_Simd128TernaryOp_ref(this, ternary, demand);
                    } else {
                        let shuffle = Operation::turboshaft_TryCast_const_1024_c504d::<
                            Simd128ShuffleOp,
                            { OperationT::<Simd128ShuffleOp>::turboshaft_opcode_d97ad },
                        >(op);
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
                                .__Cr_to_bool_const_b2e93()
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
            if merged.__Cr_to_bool_const_b2e93() {
                demand = *__Cr_optional_15d95::<DemandedByteAnalysis_DemandState>::__Cr_op_deref_67575(&raw mut merged);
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
            if merged.__Cr_to_bool_const_b2e93() {
                demand = *__Cr_optional_15d95::<DemandedByteAnalysis_DemandState>::__Cr_op_deref_67575(&raw mut merged);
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
            if merged.__Cr_to_bool_const_b2e93() {
                demand = *__Cr_optional_15d95::<DemandedByteAnalysis_DemandState>::__Cr_op_deref_67575(&raw mut merged);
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
            if merged.__Cr_to_bool_const_b2e93() {
                demand = *__Cr_optional_15d95::<DemandedByteAnalysis_DemandState>::__Cr_op_deref_67575(&raw mut merged);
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
            ZoneVector_37e7::emplace_back_Simd128ShuffleOp_ptr_ref(
                &raw mut (*this).demanded_bytes_,
                &mut { shuffle },
                &raw mut demanded,
            );
        } else if !(*this).demanded_limit_reached_ {
            if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                PrintF(c"Demanded elements limit reached in RevisitShuffle\n".as_ptr(), rt::va!());
            }
            (*this).demanded_limit_reached_ = true;
        }
    }

    pub unsafe fn Revisit(this: *mut Self) {
        for multi_user in rt::each(
            ZoneVector::<DemandedByteAnalysis_MultiUserBits>::begin(&raw mut (*this).to_revisit_),
            ZoneVector::<DemandedByteAnalysis_MultiUserBits>::end(&raw mut (*this).to_revisit_),
        ) {
            if (*multi_user).FoundAllUsers() {
                let op = (*multi_user).op();
                let shuffle = Operation::turboshaft_TryCast_const_1024_c504d::<
                    Simd128ShuffleOp,
                    { OperationT::<Simd128ShuffleOp>::turboshaft_opcode_d97ad },
                >(op);
                if !shuffle.is_null() {
                    Self::RevisitShuffle(this, shuffle, (*multi_user).demand().bytes);
                }
            }
        }
        ZoneVector::<DemandedByteAnalysis_MultiUserBits>::internal_clear_b4641(&raw mut (*this).to_revisit_);
        (*this).revisit_limit_reached_ = false;
    }
}

impl WasmShuffleAnalyzer_Reduction {
    pub unsafe fn Search_Operation_ref(
        this: *mut Self,
        op: *const Operation,
    ) -> WasmShuffleAnalyzer_Reduction_SearchResult {
        let binop = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128BinopOp,
            { OperationT::<Simd128BinopOp>::turboshaft_opcode_ec625 },
        >(op);
        if !binop.is_null() {
            return Self::Search_Simd128BinopOp_ref(this, binop);
        } else {
            let phi = Operation::turboshaft_TryCast_const_1024_c504d::<
                PhiOp,
                { OperationT::<PhiOp>::turboshaft_opcode_bc690 },
            >(op);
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
        rt::local!(shuffle_bytes, __Cr_array_b7f31<u8, 16>);
        copy_n_aa3b(
            __Cr_array_b7f31::<u8, 16>::begin_const(&raw const (*shuffle_op).shuffle),
            kSimd128Size,
            __Cr_array_b7f31::<u8, 16>::begin(shuffle_bytes),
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
        // Starting at the input to an I32x4AddReduce, walk backwards through a
        // reduction tree:
        //   * I32x4Add keeps the search inside the tree by visiting both inputs.
        //   * I32x4DotI8x16S is a leaf candidate. We only record it when both inputs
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

        let binop_index = Graph::Index(Self::input_graph(this), &raw const (*binop).base.base.base);
        if !unordered_set_OpIndex_1ff8::__Cr_insert_OpIndex_ref_5f0dc(
            &raw mut (*this).visited_.base,
            &raw const binop_index,
        )
        .second
        {
            return wasm_shuffle_analyzer_reduction_search_result::kContinue;
        }
        if (*binop).kind != simd128_binop_op_kind::kI32x4Add && (*binop).kind != simd128_binop_op_kind::kI32x4DotI8x16S
        {
            return wasm_shuffle_analyzer_reduction_search_result::kContinue;
        }
        unordered_set_OpIndex_1ff8::__Cr_insert_OpIndex_ref_5f0dc(&raw mut (*this).nodes_.base, &raw const binop_index);
        let left = Graph::Get_const(Self::input_graph(this), Simd128BinopOp::left(binop).base);
        let right = Graph::Get_const(Self::input_graph(this), Simd128BinopOp::right(binop).base);
        if (*binop).kind == simd128_binop_op_kind::kI32x4Add {
            if Self::Search_Operation_ref(this, left) == wasm_shuffle_analyzer_reduction_search_result::kAbort {
                return wasm_shuffle_analyzer_reduction_search_result::kAbort;
            }
            if Self::Search_Operation_ref(this, right) == wasm_shuffle_analyzer_reduction_search_result::kAbort {
                return wasm_shuffle_analyzer_reduction_search_result::kAbort;
            }
        } else if (*binop).kind == simd128_binop_op_kind::kI32x4DotI8x16S {
            if unordered_set_OpIndex_1ff8::contains_OpIndex_ref(
                (*this).existing_dot_candidates_ as *const unordered_set_OpIndex_1ff8,
                &raw const binop_index,
            ) {
                if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                    PrintF(
                        c"Aborting reduction search at already discovered dot %d\n".as_ptr(),
                        rt::va!(binop_index.id()),
                    );
                }
                <base_SmallVector_fb147<WasmShuffleAnalyzer_DotCandidate, 2>>::base_clear_85319(
                    &raw mut (*this).dot_candidates_,
                );
                return wasm_shuffle_analyzer_reduction_search_result::kAbort;
            }
            let shuffle_left = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd128ShuffleOp,
                { OperationT::<Simd128ShuffleOp>::turboshaft_opcode_d97ad },
            >(left);
            let shuffle_right = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd128ShuffleOp,
                { OperationT::<Simd128ShuffleOp>::turboshaft_opcode_d97ad },
            >(right);
            if IsTopBottomInterleave(shuffle_left) && IsTopBottomInterleave(shuffle_right) {
                // When we generate kI32x4DotI8x16S, we use shuffles to reorder the
                // inputs to preserve the semantics. But now that we've discovered that
                // the result is being horizontally reduced, we know the order of the
                // summation is not important. So, we can remove those shuffles.
                if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                    PrintF(
                        c"Found a Dot candidate: %d\n".as_ptr(),
                        rt::va!(Graph::Index(Self::input_graph(this), &raw const (*binop).base.base.base).id()),
                    );
                }
                <base_SmallVector_fb147<WasmShuffleAnalyzer_DotCandidate, 2>>::emplace_back_OpIndex_V_Simd128_V_Simd128(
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
        if !unordered_set_OpIndex_1ff8::__Cr_insert_OpIndex_ref_5f0dc(
            &raw mut (*this).visited_.base,
            &raw const phi_index,
        )
        .second
        {
            return wasm_shuffle_analyzer_reduction_search_result::kContinue;
        }
        unordered_set_OpIndex_1ff8::__Cr_insert_OpIndex_ref_5f0dc(&raw mut (*this).nodes_.base, &raw const phi_index);
        if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
            PrintF(c"Found new phi %d\n".as_ptr(), rt::va!(phi_index.id()));
        }
        let range_1 = OperationT::<PhiOp>::turboshaft_inputs_const_1f6ad(phi as *const OperationT<PhiOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            if Self::Search_Operation_ref(this, Graph::Get_const(Self::input_graph(this), input))
                == wasm_shuffle_analyzer_reduction_search_result::kAbort
            {
                return wasm_shuffle_analyzer_reduction_search_result::kAbort;
            }
        }
        wasm_shuffle_analyzer_reduction_search_result::kContinue
    }

    /// Iterate through all the discovered nodes and look at their users, which we
    /// should have discovered them all. The other manual checks are for reduce node
    /// users.
    pub unsafe fn UsesStayInReduction(this: *const Self, use_map: *const Simd128UseMap) -> bool {
        let mut begin_1 = unordered_set_OpIndex_1ff8::__Cr_begin_const_35b2f(&raw const (*this).nodes_.base);
        let end_1 = unordered_set_OpIndex_1ff8::__Cr_end_const_392e8(&raw const (*this).nodes_.base);
        while __Cr_op_ne_T_T_abc4b::<OpIndex, OpIndex>(begin_1, end_1) {
            let node = *begin_1.op_deref();
            let range_2 = UseMap::uses(use_map as *const UseMap, node);
            for use_ in rt::values(range_2.begin(), range_2.end()) {
                if unordered_set_OpIndex_1ff8::contains_OpIndex_ref(&raw const (*this).nodes_.base, &raw const use_) {
                    continue;
                }
                let use_op = Graph::Get_const(Self::input_graph(this), use_);
                if (*use_op).saturated_use_count.Is(0) && !Operation::IsRequiredWhenUnused(use_op) {
                    continue;
                }
                // We allow any other I32x4AddReduce operation that we didn't discover as
                // part of the search.
                let reduce = Operation::turboshaft_TryCast_const_1024_c504d::<
                    Simd128ReduceOp,
                    { OperationT::<Simd128ReduceOp>::turboshaft_opcode_76ff7 },
                >(use_op);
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
            let block_index = BlockIndex::new_u32(processed - 1);
            if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                PrintF(c"BLOCK %d\n".as_ptr(), rt::va!(block_index.id()));
            }
            let block = Graph::Get_BlockIndex_const(Self::input_graph(this), block_index);
            let mut idx_range = Graph::OperationIndices(Self::input_graph(this), block);
            let range_1 = base_Reversed_T_104_278d1::<Graph_OpIndexIterator>(&raw mut idx_range);
            let mut begin_1 =
                iterator_range::<reverse_iterator<Graph_OpIndexIterator>>::base_begin_const_1eae7(&raw const range_1);
            let end_1 =
                iterator_range::<reverse_iterator<Graph_OpIndexIterator>>::base_end_const_5cd47(&raw const range_1);
            while op_ne_OpIndexIterator_OpIndexIterator(begin_1, end_1) {
                let op_idx = begin_1.__Cr_op_deref_const_cc376();
                let op = Graph::Get_const(Self::input_graph(this), op_idx);
                Self::Process(this, op);
                reverse_iterator::<Graph_OpIndexIterator>::__Cr_op_inc_f389a(&raw mut begin_1);
            }
            DemandedByteAnalysis::Revisit(&raw mut (*this).demanded_byte_analysis_);
            // TODO(sparker): Reset the state after each block? Currently our testing
            // requires being able to look at demanded_bytes.
            processed -= 1;
        }
    }

    pub unsafe fn Process(this: *mut Self, op: *const Operation) {
        if ShouldSkipOperation(op) {
            return;
        }
        let unop = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128UnaryOp,
            { OperationT::<Simd128UnaryOp>::turboshaft_opcode_b2503 },
        >(op);
        if !unop.is_null() {
            Self::ProcessUnary(this, unop);
            return;
        }
        let binop = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128BinopOp,
            { OperationT::<Simd128BinopOp>::turboshaft_opcode_ec625 },
        >(op);
        if !binop.is_null() {
            Self::ProcessBinary(this, binop);
            return;
        }
        let shuffle_op = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128ShuffleOp,
            { OperationT::<Simd128ShuffleOp>::turboshaft_opcode_d97ad },
        >(op);
        if !shuffle_op.is_null() {
            Self::ProcessShuffle(this, shuffle_op);
            return;
        }
        let replace_op = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128ReplaceLaneOp,
            { OperationT::<Simd128ReplaceLaneOp>::turboshaft_opcode_a6495 },
        >(op);
        if !replace_op.is_null() {
            Self::ProcessReplaceLane(this, replace_op);
            return;
        }
        let extract_op = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128ExtractLaneOp,
            { OperationT::<Simd128ExtractLaneOp>::turboshaft_opcode_f1368 },
        >(op);
        if !extract_op.is_null() {
            Self::ProcessExtractLane(this, extract_op);
            return;
        }
        let lane_op = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128LaneMemoryOp,
            { OperationT::<Simd128LaneMemoryOp>::turboshaft_opcode_b90c7 },
        >(op);
        if !lane_op.is_null() {
            Self::ProcessLaneMemory(this, lane_op);
            return;
        }
        let reduce_op = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128ReduceOp,
            { OperationT::<Simd128ReduceOp>::turboshaft_opcode_76ff7 },
        >(op);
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
        let load = Operation::turboshaft_TryCast_const_1024_c504d::<
            LoadOp,
            { OperationT::<LoadOp>::turboshaft_opcode_52898 },
        >(Graph::Get_const(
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

/// Searches for a contiguous window of size `shuffle_in_demanded` within
/// `shuffle` such that all elements in the window are sourced from `side`, and
/// all elements outside of the window are sourced from the other side. Returns
/// both the matching output window and the corresponding input window if one
/// exists. Examples accepted for the left side are: [ 9 ] [ 8, 9 ]
/// [ 2, 3, 4, 5 ] [ 5, 4, 3, 2 ] [ 3, 2, 5, 4 ] [ 3, 3, 3, 3 ]
/// [ 0, 2, 4, 6, 8, 10, 12, 14 ]. In these cases, we also have to ensure
/// that there's not another instance of a value 0-15 in the shuffle.
pub unsafe fn GetWindows(
    shuffle_in: *const Simd128ShuffleOp,
    shuffle_out: *const Simd128ShuffleOp,
    shuffle: __Cr_span_af3c9<u8, *const u8>,
    side: ShuffleSide,
    shuffle_in_demanded: DemandedBytes,
) -> __Cr_optional_15d95<ShuffleWindows> {
    let window_size = shuffle_in_demanded.bytes() as usize;
    if window_size > shuffle.size() {
        return __Cr_optional_15d95::<ShuffleWindows>::__Cr_new_0c043();
    }
    let in_range = GetWindows_Lambda { side };
    // Sliding window over the demanded shuffle output bytes. Stop once a full
    // window would exceed bounds.
    let mut i: usize = 0;
    while i.wrapping_add(window_size) <= shuffle.size() {
        'next: {
            let before = shuffle.__Cr_first_usize_const_df221(i);
            let window = shuffle.__Cr_subspan_usize_usize_const_b53e7(i, window_size);
            let after = shuffle.__Cr_subspan_usize_usize_const_b53e7(i.wrapping_add(window_size), dynamic_extent);
            // Test for a valid range in the window, with no other instances of
            // in_range.
            if all_of___wrap_iter_const_u8_ptr_Lambda(window.begin(), window.__Cr_end_const_2c54d(), in_range)
                && none_of___wrap_iter_const_u8_ptr_Lambda(after.begin(), after.__Cr_end_const_2c54d(), in_range)
                && none_of___wrap_iter_const_u8_ptr_Lambda(before.begin(), before.__Cr_end_const_2c54d(), in_range)
            {
                let shuffle_out_window =
                    WasmShuffleAnalyzer_ShuffleWindow::new(shuffle_out, i as u8, shuffle_in_demanded);
                let input_demanded = shuffle_out_window.InputDemanded();
                let input_begin = (shuffle_out_window.LowestInputByte() as i32 % kSimd128Size) as u8;
                // InputDemanded will round up to the nearest power of two, so ensure that
                // the range is still in-bounds.
                if input_begin as i32 + input_demanded.bytes() as i32 > kSimd128Size {
                    break 'next;
                }
                let shuffle_in_window = WasmShuffleAnalyzer_ShuffleWindow::new(shuffle_in, input_begin, input_demanded);
                return __Cr_optional_15d95::<ShuffleWindows>::__Cr_new_T_389_566ab(&mut ShuffleWindows {
                    shuffle_out_window,
                    shuffle_in_window,
                });
            }
        }
        i = i.wrapping_add(1);
    }
    __Cr_optional_15d95::<ShuffleWindows>::__Cr_new_0c043()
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
    /// Return true if shuffle_op will be reduced.
    pub unsafe fn ProcessShuffleOfShuffle(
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
        // And we're not restricted to half vectors. If `GetWindows` returns a
        // value, it marks both the exclusive window, in shuffle_out, that is defined
        // by shuffle_in and the corresponding input window in shuffle_in. So, for the
        // below shuffle we'd find that shuffle_out.left() could be reduced to
        // DemandedBytes::Low(8) because there's a single 8-byte window, in
        // shuffle_out, that reads from its left input.
        //
        // shuffle_out = [ 19, 18, 17, 16, 2, 3, 2, 3, 2, 3, 2, 3, 20, 21, 22, 23 ]
        //                                 ^
        //                                 |
        //      GetWindows().shuffle_out_window.begin_index() = 4
        //
        // Once we create a ShuffleWindow, from shuffle_out, it can be deduced that
        // only two bytes of shuffle_in are used. So:
        // shuffle_out_window.begin_index() == 4.
        // shuffle_out_window.LowestInputByte() == 2
        // shuffle_out_window.InputDemanded() == 2.
        //
        // shuffle_in_window.begin_index() == 2
        // shuffle_in_window.demanded_bytes() == 2
        //
        // shuffle_in will be added to the shuffle_to_shift list, with
        // DemandedBytes::Low(2), and its begin_index set to 2. When this shuffle
        // is reduced, it will now write bytes 2 and 3 into bytes 0 and 1.
        // shuffle_out will be added to the shuffles_to_read_shifted list which will
        // update its shuffle array to look at indices 0 and 1, instead of 2 and 3.

        // If shuffle_out is already scheduled to be shifted to expose a specific
        // window at index 0, its unshifted elements cannot be used as shuffle_out
        // without conflicting coordinate transformations.
        if Self::IsShuffleToShift(this, shuffle_out) {
            return false;
        }
        let shuffle_out_demanded = Self::GetDemandedBytes(this, &raw const (*shuffle_out).base.base.base);
        let shuffle_out_bytes = __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
            __Cr_array_b7f31::<u8, 16>::data_const(&raw const (*shuffle_out).shuffle),
            shuffle_out_demanded.bytes() as usize,
        );
        {
            let mut t_1 = rt::room!([i32; 4]);
            *(&raw mut t_1 as *mut i32) = 8;
            *(&raw mut t_1 as *mut i32).add(1) = 4;
            *(&raw mut t_1 as *mut i32).add(2) = 2;
            *(&raw mut t_1 as *mut i32).add(3) = 1;
            let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const i32, __size_: 4 };
            for at_1 in rt::each(range_1.begin(), range_1.end()) {
                let bytes = *at_1 as u8;
                let shuffle_in_demanded = DemandedBytes::Low_u8(bytes);
                let mut maybe_windows =
                    GetWindows(shuffle_in, shuffle_out, shuffle_out_bytes, side, shuffle_in_demanded);
                if __Cr_optional_15d95::<ShuffleWindows>::__Cr_to_bool_const_7821f(&raw const maybe_windows) {
                    let mut shuffle_out_window =
                        (*__Cr_optional_15d95::<ShuffleWindows>::__Cr_op_arrow_35013(&raw mut maybe_windows))
                            .shuffle_out_window;
                    let mut shuffle_in_window =
                        (*__Cr_optional_15d95::<ShuffleWindows>::__Cr_op_arrow_35013(&raw mut maybe_windows))
                            .shuffle_in_window;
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
                                    *__Cr_array_b7f31::<u8, 16>::op_index_const(&raw const (*shuffle_out).shuffle, 0)
                                        as i32,
                                    *__Cr_array_b7f31::<u8, 16>::op_index_const(&raw const (*shuffle_out).shuffle, 1)
                                        as i32,
                                    *__Cr_array_b7f31::<u8, 16>::op_index_const(&raw const (*shuffle_out).shuffle, 2)
                                        as i32,
                                    *__Cr_array_b7f31::<u8, 16>::op_index_const(&raw const (*shuffle_out).shuffle, 3)
                                        as i32,
                                    *__Cr_array_b7f31::<u8, 16>::op_index_const(&raw const (*shuffle_out).shuffle, 4)
                                        as i32,
                                    *__Cr_array_b7f31::<u8, 16>::op_index_const(&raw const (*shuffle_out).shuffle, 5)
                                        as i32,
                                    *__Cr_array_b7f31::<u8, 16>::op_index_const(&raw const (*shuffle_out).shuffle, 6)
                                        as i32,
                                    *__Cr_array_b7f31::<u8, 16>::op_index_const(&raw const (*shuffle_out).shuffle, 7)
                                        as i32,
                                    *__Cr_array_b7f31::<u8, 16>::op_index_const(&raw const (*shuffle_out).shuffle, 8)
                                        as i32,
                                    *__Cr_array_b7f31::<u8, 16>::op_index_const(&raw const (*shuffle_out).shuffle, 9)
                                        as i32,
                                    *__Cr_array_b7f31::<u8, 16>::op_index_const(&raw const (*shuffle_out).shuffle, 10)
                                        as i32,
                                    *__Cr_array_b7f31::<u8, 16>::op_index_const(&raw const (*shuffle_out).shuffle, 11)
                                        as i32,
                                    *__Cr_array_b7f31::<u8, 16>::op_index_const(&raw const (*shuffle_out).shuffle, 12)
                                        as i32,
                                    *__Cr_array_b7f31::<u8, 16>::op_index_const(&raw const (*shuffle_out).shuffle, 13)
                                        as i32,
                                    *__Cr_array_b7f31::<u8, 16>::op_index_const(&raw const (*shuffle_out).shuffle, 14)
                                        as i32,
                                    *__Cr_array_b7f31::<u8, 16>::op_index_const(&raw const (*shuffle_out).shuffle, 15)
                                        as i32
                                ),
                            );
                        }
                    }
                    // The incoming shuffle can be reduced because, at least a part of, it
                    // defines a consecutive part of shuffle_out.

                    if shuffle_in_window.OutputDemanded().IsAll() {
                        continue;
                    }
                    // Use shuffle_out_window to obtain the begin index of shuffle_in. And we
                    // look at the indices used by shuffle_out to recalculate DemandedBytes
                    // for shuffle_in too.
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
                        base_SmallVector_cb3a9::<WasmShuffleAnalyzer_ShuffleWindow, 8>::base_emplace_back_T_219_08e09(
                            &raw mut (*this).shuffles_to_shift_.base,
                            &raw mut shuffle_in_window,
                        );
                        // shuffle_out.shuffle will need to be updated to read the modified
                        // shuffle_in.
                        base_SmallVector_cb3a9::<WasmShuffleAnalyzer_ShuffleWindow, 8>::base_emplace_back_T_219_08e09(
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
            __Cr_swap_T_T_41_4e003::<OpIndex>(&raw mut first_idx, &raw mut second_idx);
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
        let second = Graph::Get_const(WasmShuffleAnalyzer::input_graph((*this).this_), second_idx);
        let second_effects = Operation::Effects(second);
        let mut prev_idx = Graph::PreviousIndex(WasmShuffleAnalyzer::input_graph((*this).this_), second_idx);
        let second_is_trapping_load = Operation::IsTrappingLoad(second);
        while prev_idx.op_ne(first_idx) {
            let prev_op = Graph::Get_const(WasmShuffleAnalyzer::input_graph((*this).this_), prev_idx);
            let prev_effects = Operation::Effects(prev_op);
            let both_protected = second_is_trapping_load && Operation::IsTrappingLoad(prev_op);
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
            <base_SmallVector_fb147<WasmShuffleAnalyzer_DeinterleaveLoadCandidate, 8>>::emplace_back_Kind_ref_a845(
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
            rt::local!(shuffle_bytes, __Cr_array_b7f31<u8, 16>);
            copy_n_aa3b(
                __Cr_array_b7f31::<u8, 16>::begin_const(&raw const (*shuffle).shuffle),
                kSimd128Size,
                __Cr_array_b7f31::<u8, 16>::begin(shuffle_bytes),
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
        shuffles: *mut SmallZoneVector<*const Simd128ShuffleOp, 8>,
        other_shuffles: *const SmallZoneVector<*const Simd128ShuffleOp, 8>,
        is_even: bool,
        kind: Simd128LoadPairDeinterleaveOp_Kind,
    ) {
        base_SmallVector_cb3a9::<*const Simd128ShuffleOp, 8>::push_back(
            shuffles as *mut base_SmallVector_cb3a9<*const Simd128ShuffleOp, 8>,
            (*this).shuffle,
        );
        let mut other_shuffle =
            WasmShuffleAnalyzer::GetOtherShuffleUser((*this).this_, (*this).left, (*this).right, other_shuffles);
        if other_shuffle.__Cr_to_bool_const_b2e93() {
            if is_even {
                WasmShuffleAnalyzer::AddLoadMultipleCandidate(
                    (*this).this_,
                    (*this).shuffle,
                    *__Cr_optional_15d95::<*const Simd128ShuffleOp>::__Cr_value_f7c19(&raw mut other_shuffle),
                    (*this).left,
                    (*this).right,
                    kind,
                );
            } else {
                WasmShuffleAnalyzer::AddLoadMultipleCandidate(
                    (*this).this_,
                    *__Cr_optional_15d95::<*const Simd128ShuffleOp>::__Cr_value_f7c19(&raw mut other_shuffle),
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
        let mut max = __Cr_optional_15d95::<u8>::__Cr_new_7944d();
        for i in 0..count as u32 {
            let index = *__Cr_array_b7f31::<u8, 16>::op_index_const(
                &raw const (*shuffle).shuffle,
                (start_index as u32 + i) as usize,
            );
            if InRange(index, side) {
                max = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(
                    ((index as i32 % kSimd128Size) as u8)
                        .max(__Cr_optional_15d95::<u8>::value_or_const(&raw const max, &mut 0)),
                );
            }
        }
        if max.__Cr_to_bool_const_b2e93() {
            // input can be reduced.
            if (*v8_flags.p()).trace_wasm_simd_shuffle.to_bool() {
                PrintF(
                    c"Can reduce Op %d based upon max used index: %d\n".as_ptr(),
                    rt::va!(input.id(), *__Cr_optional_15d95::<u8>::__Cr_value_f7c19(&raw mut max) as i32),
                );
            }
            DemandedByteAnalysis::Add_DemandedBytes(
                &raw mut (*this).demanded_byte_analysis_,
                input,
                DemandedBytes::LowFromMaxShuffleIndex(*__Cr_optional_15d95::<u8>::__Cr_value_f7c19(&raw mut max)),
            );
        }
    }

    pub unsafe fn ProcessShuffle(this: *mut Self, shuffle: *const Simd128ShuffleOp) {
        let mut reduced_left = false;
        let mut reduced_right = false;
        let left = Graph::Get_const(Self::input_graph(this), Simd128ShuffleOp::left(shuffle).base);
        let right = Graph::Get_const(Self::input_graph(this), Simd128ShuffleOp::right(shuffle).base);
        if (*shuffle).kind != simd128_shuffle_op_kind::kI8x16 {
            return;
        }
        // Experimental flags controls the generation of deinterleaving loads.
        if FlagValues::wasm_deinterleave_loads.to_bool() {
            let load_left = Operation::turboshaft_TryCast_const_1024_c504d::<
                LoadOp,
                { OperationT::<LoadOp>::turboshaft_opcode_52898 },
            >(left);
            let load_right = Operation::turboshaft_TryCast_const_1024_c504d::<
                LoadOp,
                { OperationT::<LoadOp>::turboshaft_opcode_52898 },
            >(right);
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
            let shuffle_left = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd128ShuffleOp,
                { OperationT::<Simd128ShuffleOp>::turboshaft_opcode_d97ad },
            >(left);
            let shuffle_right = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd128ShuffleOp,
                { OperationT::<Simd128ShuffleOp>::turboshaft_opcode_d97ad },
            >(right);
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

pub unsafe fn GetNarrowShuffleMask_1(
    lower_lanes: *const __Cr_array_b7f31<u8, 8>,
    upper_lanes: *const __Cr_array_b7f31<u8, 8>,
) -> __Cr_array_b7f31<u8, 16> {
    let mut replacement_mask = __Cr_array_b7f31::<u8, 16> { __elems_: [0; 16] };
    let write_mask_half = GetNarrowShuffleMask_Lambda::<1> { replacement_mask: &raw mut replacement_mask };
    GetNarrowShuffleMask_Lambda::<1>::local_call_array_u8_8_ref_i32_const_e08c4(
        &raw const write_mask_half,
        lower_lanes,
        0,
    );
    GetNarrowShuffleMask_Lambda::<1>::local_call_array_u8_8_ref_i32_const_e08c4(
        &raw const write_mask_half,
        upper_lanes,
        kSimd128HalfSize,
    );
    replacement_mask
}

pub unsafe fn GetNarrowShuffleMask_2(
    lower_lanes: *const __Cr_array_b7f31<u8, 8>,
    upper_lanes: *const __Cr_array_b7f31<u8, 8>,
) -> __Cr_array_b7f31<u8, 16> {
    let mut replacement_mask = __Cr_array_b7f31::<u8, 16> { __elems_: [0; 16] };
    let write_mask_half = GetNarrowShuffleMask_Lambda::<2> { replacement_mask: &raw mut replacement_mask };
    GetNarrowShuffleMask_Lambda::<2>::local_call_array_u8_8_ref_i32_const_208b7(
        &raw const write_mask_half,
        lower_lanes,
        0,
    );
    GetNarrowShuffleMask_Lambda::<2>::local_call_array_u8_8_ref_i32_const_208b7(
        &raw const write_mask_half,
        upper_lanes,
        kSimd128HalfSize,
    );
    replacement_mask
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNarrowShuffleMask_Lambda<const kNarrowedLaneBytes: i32> {
    pub replacement_mask: *mut __Cr_array_b7f31<u8, 16>,
}

impl GetNarrowShuffleMask_Lambda<1> {
    #[inline]
    pub unsafe fn local_call_array_u8_8_ref_i32_const_e08c4(
        this: *const Self,
        lanes: *const __Cr_array_b7f31<u8, 8>,
        output_byte_offset: i32,
    ) {
        // Number of lanes after both inputs' lowest eight bytes were widened.
        let lanes_per_input = kSimd128HalfSize / 1;
        for output_lane in 0..lanes_per_input {
            let source_lane = *__Cr_array_b7f31::<u8, 8>::op_index_const(lanes, output_lane as usize);
            // Second widened vector's indices start after the first's indices.
            let source_offset = if (source_lane as i32) < lanes_per_input {
                source_lane as i32
            } else {
                kSimd128Size + (source_lane as i32 - lanes_per_input)
            } as u8;
            let replacement_byte_offset = output_byte_offset.wrapping_add(output_lane);
            // Select each byte of the original lane.
            for byte in 0..1i32 {
                *__Cr_array_b7f31::<u8, 16>::op_index(
                    (*this).replacement_mask,
                    (replacement_byte_offset + byte) as usize,
                ) = source_offset.wrapping_add(byte as u8);
            }
        }
    }
}

impl GetNarrowShuffleMask_Lambda<2> {
    #[inline]
    pub unsafe fn local_call_array_u8_8_ref_i32_const_208b7(
        this: *const Self,
        lanes: *const __Cr_array_b7f31<u8, 8>,
        output_byte_offset: i32,
    ) {
        // Number of lanes after both inputs' lowest eight bytes were widened.
        let lanes_per_input = kSimd128HalfSize / 2;
        for output_lane in 0..lanes_per_input {
            let source_lane = *__Cr_array_b7f31::<u8, 8>::op_index_const(lanes, output_lane as usize);
            // Second widened vector's indices start after the first's indices.
            let source_offset = if (source_lane as i32) < lanes_per_input {
                source_lane as i32 * 2
            } else {
                kSimd128Size + (source_lane as i32 - lanes_per_input) * 2
            } as u8;
            let replacement_byte_offset = output_byte_offset.wrapping_add(output_lane * 2);
            // Select each byte of the original lane.
            for byte in 0..2i32 {
                *__Cr_array_b7f31::<u8, 16>::op_index(
                    (*this).replacement_mask,
                    replacement_byte_offset.wrapping_add(byte) as usize,
                ) = source_offset.wrapping_add(byte as u8);
            }
        }
    }
}

impl WasmShuffleAnalyzer {
    /// Reduce low-half widens, lower/upper-half shuffles and narrowing with the
    /// same signedness into one shuffle of the byte or half-word inputs.
    pub unsafe fn ProcessNarrowShuffle(this: *mut Self, binop: *const Simd128BinopOp) {
        let low_widen_kind: Simd128UnaryOp_Kind = match (*binop).kind {
            simd128_binop_op_kind::kI8x16SConvertI16x8 => simd128_unary_op_kind::kI16x8SConvertI8x16Low,
            simd128_binop_op_kind::kI8x16UConvertI16x8 => simd128_unary_op_kind::kI16x8UConvertI8x16Low,
            simd128_binop_op_kind::kI16x8SConvertI32x4 => simd128_unary_op_kind::kI32x4SConvertI16x8Low,
            simd128_binop_op_kind::kI16x8UConvertI32x4 => simd128_unary_op_kind::kI32x4UConvertI16x8Low,
            _ => return,
        };
        let graph = Self::input_graph(this);
        let lower = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128ShuffleOp,
            { OperationT::<Simd128ShuffleOp>::turboshaft_opcode_d97ad },
        >(Graph::Get_const(graph, Simd128BinopOp::left(binop).base));
        let upper = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128ShuffleOp,
            { OperationT::<Simd128ShuffleOp>::turboshaft_opcode_d97ad },
        >(Graph::Get_const(graph, Simd128BinopOp::right(binop).base));
        if lower.is_null()
            || upper.is_null()
            || (*lower).kind != simd128_shuffle_op_kind::kI8x16
            || (*upper).kind != simd128_shuffle_op_kind::kI8x16
            || Simd128ShuffleOp::left(lower).base.op_ne(Simd128ShuffleOp::left(upper).base)
            || Simd128ShuffleOp::right(lower).base.op_ne(Simd128ShuffleOp::right(upper).base)
        {
            return;
        }
        let ext1 = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128UnaryOp,
            { OperationT::<Simd128UnaryOp>::turboshaft_opcode_b2503 },
        >(Graph::Get_const(graph, Simd128ShuffleOp::left(lower).base));
        let ext2 = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128UnaryOp,
            { OperationT::<Simd128UnaryOp>::turboshaft_opcode_b2503 },
        >(Graph::Get_const(graph, Simd128ShuffleOp::right(lower).base));
        // Check the low-half widens' width and signedness matches the narrowing op.
        if ext1.is_null() || ext2.is_null() || (*ext1).kind != low_widen_kind || (*ext2).kind != low_widen_kind {
            return;
        }
        let lower_indices = __Cr_array_b7f31::<u8, 16>::data_const(&raw const (*lower).shuffle);
        let upper_indices = __Cr_array_b7f31::<u8, 16>::data_const(&raw const (*upper).shuffle);
        let mut lower_mask = __Cr_array_b7f31::<u8, 8> { __elems_: [0; 8] };
        let mut upper_mask = __Cr_array_b7f31::<u8, 8> { __elems_: [0; 8] };
        let replacement_mask: __Cr_array_b7f31<u8, 16> = if low_widen_kind
            == simd128_unary_op_kind::kI16x8SConvertI8x16Low
            || low_widen_kind == simd128_unary_op_kind::kI16x8UConvertI8x16Low
        {
            if !SimdShuffle::TryMatch16x8Shuffle(lower_indices, __Cr_array_b7f31::<u8, 8>::data(&raw mut lower_mask))
                || !SimdShuffle::TryMatch16x8Shuffle(
                    upper_indices,
                    __Cr_array_b7f31::<u8, 8>::data(&raw mut upper_mask),
                )
            {
                return;
            }
            GetNarrowShuffleMask_1(&raw const lower_mask, &raw const upper_mask)
        } else {
            if !SimdShuffle::TryMatch32x4Shuffle(lower_indices, __Cr_array_b7f31::<u8, 8>::data(&raw mut lower_mask))
                || !SimdShuffle::TryMatch32x4Shuffle(
                    upper_indices,
                    __Cr_array_b7f31::<u8, 8>::data(&raw mut upper_mask),
                )
            {
                return;
            }
            GetNarrowShuffleMask_2(&raw const lower_mask, &raw const upper_mask)
        };
        <base_SmallVector_fb147<WasmShuffleAnalyzer_NarrowShuffleCandidate, 4>>::base_push_back_T_935c9(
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
    pub unsafe fn Low<const NUM_BYTES: u8>() -> Self { Self::new(NUM_BYTES) }

    #[inline]
    pub unsafe fn All() -> Self { Self::Low::<16>() }

    #[inline]
    pub unsafe fn Low_u8(num_bytes: u8) -> Self {
        match num_bytes {
            1 => Self::Low::<1>(),
            2 => Self::Low::<2>(),
            4 => Self::Low::<4>(),
            8 => Self::Low::<8>(),
            16 => Self::Low::<16>(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn LowFromTotalBytes(total_bytes: u8) -> Self { Self::Low_u8(bit_ceil_u8(total_bytes)) }

    #[inline]
    pub unsafe fn LowFromLane(bytes_per_lane: u8, lane_index: u8) -> Self {
        let total_bytes = bytes_per_lane.wrapping_mul(lane_index.wrapping_add(1));
        Self::LowFromTotalBytes(total_bytes)
    }

    #[inline]
    pub unsafe fn LowFromMaxShuffleIndex(index: u8) -> Self {
        Self::Low_u8(bit_ceil_u8((1 + index as i32 % kSimd128Size) as u8))
    }

    /// Halve the number of demanded low bytes, to a limit.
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
    pub to_revisit_: ZoneVector<DemandedByteAnalysis_MultiUserBits>,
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

pub static DemandedByteAnalysis_unary_low_half_ops: rt::Const<__Cr_array_b7f31<Simd128UnaryOp_Kind, 10>> =
    rt::Const::new(__Cr_array_b7f31::<Simd128UnaryOp_Kind, 10> {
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

pub static DemandedByteAnalysis_binary_low_half_ops: rt::Const<__Cr_array_b7f31<u8, 6>> =
    rt::Const::new(__Cr_array_b7f31::<u8, 6> {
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
        !__Cr_op_eq_T_T_1f82b::<Simd128UnaryOp_Kind>(
            __Cr_find_T_T_T_232_cd1c3::<Simd128UnaryOp_Kind>(
                __Cr_array_b7f31::<Simd128UnaryOp_Kind, 10>::begin_const(DemandedByteAnalysis_unary_low_half_ops.p()),
                __Cr_array_b7f31::<Simd128UnaryOp_Kind, 10>::end_const(DemandedByteAnalysis_unary_low_half_ops.p()),
                kind,
            ),
            __Cr_array_b7f31::<Simd128UnaryOp_Kind, 10>::end_const(DemandedByteAnalysis_unary_low_half_ops.p()),
        )
    }

    #[inline]
    pub unsafe fn IsBinaryLowHalfOp(kind: Simd128BinopOp_Kind) -> bool {
        !__Cr_op_eq_T_T_1f82b::<Simd128BinopOp_Kind>(
            __Cr_find_T_T_T_232_cd1c3::<Simd128BinopOp_Kind>(
                __Cr_array_b7f31::<u8, 6>::begin_const(DemandedByteAnalysis_binary_low_half_ops.p()),
                __Cr_array_b7f31::<u8, 6>::end_const(DemandedByteAnalysis_binary_low_half_ops.p()),
                kind,
            ),
            __Cr_array_b7f31::<u8, 6>::end_const(DemandedByteAnalysis_binary_low_half_ops.p()),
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
        (*this).to_revisit_ = ZoneVector::<DemandedByteAnalysis_MultiUserBits>::new((*this).phase_zone_);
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
        unordered_set_2766::count_Operation_ptr_ref(&raw const (*this).visited_.base, &raw const op) != 0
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
    pub shuffles_to_shift_: SmallZoneVector<WasmShuffleAnalyzer_ShuffleWindow, 8>,
    pub shuffles_to_read_shifted_: SmallZoneVector<WasmShuffleAnalyzer_ShuffleWindow, 8>,
    pub load_lane_candidates_: ZoneUnorderedMap_const_LoadOp_ptr_f9fd,
    pub load_lanes_: ZoneUnorderedMap_909e,
    pub even_64x2_shuffles_: SmallZoneVector<*const Simd128ShuffleOp, 8>,
    pub odd_64x2_shuffles_: SmallZoneVector<*const Simd128ShuffleOp, 8>,
    pub even_32x4_shuffles_: SmallZoneVector<*const Simd128ShuffleOp, 8>,
    pub odd_32x4_shuffles_: SmallZoneVector<*const Simd128ShuffleOp, 8>,
    pub even_16x8_shuffles_: SmallZoneVector<*const Simd128ShuffleOp, 8>,
    pub odd_16x8_shuffles_: SmallZoneVector<*const Simd128ShuffleOp, 8>,
    pub even_8x16_shuffles_: SmallZoneVector<*const Simd128ShuffleOp, 8>,
    pub odd_8x16_shuffles_: SmallZoneVector<*const Simd128ShuffleOp, 8>,
    pub deinterleave_load_candidates_: base_SmallVector_fb147<WasmShuffleAnalyzer_DeinterleaveLoadCandidate, 8>,
    pub dot_candidate_nodes_: ZoneUnorderedSet_OpIndex,
    pub dot_candidates_: base_SmallVector_fb147<WasmShuffleAnalyzer_DotCandidate, 4>,
    pub narrow_shuffle_candidates_: base_SmallVector_fb147<WasmShuffleAnalyzer_NarrowShuffleCandidate, 4>,
}

impl rt::Destroy for WasmShuffleAnalyzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmShuffleAnalyzer) { WasmShuffleAnalyzer::dtor(this) }
}

impl WasmShuffleAnalyzer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <base_SmallVector_fb147<WasmShuffleAnalyzer_NarrowShuffleCandidate, 4>>::base_dtor_3888b(
            &raw mut (*this).narrow_shuffle_candidates_,
        );
        <base_SmallVector_fb147<WasmShuffleAnalyzer_DotCandidate, 4>>::base_dtor_3888b(
            &raw mut (*this).dot_candidates_,
        );
        ZoneUnorderedSet_OpIndex::dtor(&raw mut (*this).dot_candidate_nodes_);
        <base_SmallVector_fb147<WasmShuffleAnalyzer_DeinterleaveLoadCandidate, 8>>::base_dtor_3888b(
            &raw mut (*this).deinterleave_load_candidates_,
        );
        ZoneUnorderedMap_909e::internal_dtor_01029(&raw mut (*this).load_lanes_);
        ZoneUnorderedMap_const_LoadOp_ptr_f9fd::internal_dtor_01029(&raw mut (*this).load_lane_candidates_);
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
    pub shuffle: __Cr_array_b7f31<u8, 16>,
}

/// To represent a shuffle that has one, or more, shuffles as inputs, or a
/// shuffle that is used by another shuffle.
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

    /// Calculate DemandedBytes of the input from the span of indices that
    /// this shuffle uses.
    #[inline]
    pub unsafe fn InputDemanded(self) -> DemandedBytes {
        // Check that the range covered by this window is exclusively reading from
        // either the left or right input.
        let input_msb = *max_element_const_u8_ptr(self.begin(), self.end());
        let span = input_msb.wrapping_sub(self.LowestInputByte()).wrapping_add(1);
        DemandedBytes::LowFromTotalBytes(span)
    }

    /// Demanded bytes of shuffle.
    #[inline]
    pub unsafe fn OutputDemanded(self) -> DemandedBytes { self.demanded_ }

    /// If LSB used byte of the input isn't 0 or 16, which would be the LSB of
    /// the left or right input, then the input shuffle will need to be shifted
    /// left.
    #[inline]
    pub unsafe fn InputRequiresShift(self) -> bool { self.LowestInputByte() as i32 % kSimd128Size != 0 }

    #[inline]
    pub unsafe fn ReadShifted(self, shuffle: *mut __Cr_array_b7f31<u8, 16>) {
        let base = if self.LowestInputByte() as i32 >= kSimd128Size { kSimd128Size } else { 0i32 } as u8;
        let input_lsb = self.LowestInputByte();
        transform_const_u8_ptr_73bb(
            self.begin(),
            self.end(),
            __Cr_array_b7f31::<u8, 16>::begin(shuffle).__Cr_op_add_isize_const_972f5(self.begin_index() as isize),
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
        *(*this).base as i32 + original as i32 - *(*this).input_lsb as i32
    }
}

impl WasmShuffleAnalyzer_ShuffleWindow {
    #[inline]
    pub unsafe fn Shift(self, shuffle: *mut __Cr_array_b7f31<u8, 16>) {
        copy_n_4986(
            __Cr_array_b7f31::<u8, 16>::begin(shuffle).__Cr_op_add_isize_const_972f5(self.begin_index() as isize),
            self.OutputDemanded().bytes(),
            __Cr_array_b7f31::<u8, 16>::begin(shuffle),
        );
    }

    /// The least-significant byte of the input which is used by the shuffle, in
    /// the inclusive range: 0-31.
    #[inline]
    pub unsafe fn LowestInputByte(self) -> u8 { *min_element_const_u8_ptr(self.begin(), self.end()) }

    /// Pointer to the beginning of the window.
    #[inline]
    pub unsafe fn begin(self) -> *const u8 {
        __Cr_array_b7f31::<u8, 16>::data_const(&raw const (*self.shuffle_).shuffle).offset(self.begin_index() as isize)
    }

    /// Pointer to the past-the-end element of the window.
    #[inline]
    pub unsafe fn end(self) -> *const u8 {
        if self.begin_index() as i32 + self.OutputDemanded().bytes() as i32 >= kSimd128Size {
            return __Cr_array_b7f31::<u8, 16>::data_const(&raw const (*self.shuffle()).shuffle)
                .offset(kSimd128Size as isize);
        }
        self.begin().offset(self.OutputDemanded().bytes() as isize)
    }

    /// The index into the shuffle byte array.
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

/// Represents one candidate dot-product reduction rooted at an
/// I32x4AddReduce. The search walks backwards through a tree of I32x4Add,
/// Phi, and I32x4DotI8x16S operations, collecting dots whose generated input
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
pub struct WasmShuffleAnalyzer_Reduction {
    pub input_graph_: *const Graph,
    /// The set of I32x4DotI8x16S operations that we've previously discovered
    /// in a different search.
    pub existing_dot_candidates_: *const ZoneUnorderedSet_OpIndex,
    pub phase_zone_: *mut Zone,
    /// All the operations that we've discovered during the search.
    pub visited_: ZoneUnorderedSet_OpIndex,
    /// All the operations that are considered a part of the reduction, which
    /// are: I32x4Add, I32x4DotI8x16S and Phis.
    pub nodes_: ZoneUnorderedSet_OpIndex,
    /// The list of candidates that this search discovers.
    pub dot_candidates_: base_SmallVector_fb147<WasmShuffleAnalyzer_DotCandidate, 2>,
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
    pub unsafe fn GetDotCandidate(
        this: *mut Self,
        node: OpIndex,
    ) -> __Cr_optional_15d95<WasmShuffleAnalyzer_DotCandidate> {
        for candidate in rt::each(
            <base_SmallVector_fb147<WasmShuffleAnalyzer_DotCandidate, 4>>::begin(&raw mut (*this).dot_candidates_),
            <base_SmallVector_fb147<WasmShuffleAnalyzer_DotCandidate, 4>>::end(&raw mut (*this).dot_candidates_),
        ) {
            if (*candidate).dot.op_eq(node) {
                return __Cr_optional_15d95::<WasmShuffleAnalyzer_DotCandidate>::__Cr_new_T_389_124fd(*candidate);
            }
        }
        __Cr_optional_15d95::<WasmShuffleAnalyzer_DotCandidate>::__Cr_new_0c043()
    }

    #[inline]
    pub unsafe fn GetNarrowShuffleCandidate(
        this: *const Self,
        node: OpIndex,
    ) -> __Cr_optional_15d95<WasmShuffleAnalyzer_NarrowShuffleCandidate> {
        for candidate in rt::each(
            <base_SmallVector_fb147<WasmShuffleAnalyzer_NarrowShuffleCandidate, 4>>::begin_const(
                &raw const (*this).narrow_shuffle_candidates_,
            ),
            <base_SmallVector_fb147<WasmShuffleAnalyzer_NarrowShuffleCandidate, 4>>::end_const(
                &raw const (*this).narrow_shuffle_candidates_,
            ),
        ) {
            if (*candidate).narrow.op_eq(node) {
                return __Cr_optional_15d95::<WasmShuffleAnalyzer_NarrowShuffleCandidate>::__Cr_new_T_389_bd653(
                    candidate,
                );
            }
        }
        __Cr_optional_15d95::<WasmShuffleAnalyzer_NarrowShuffleCandidate>::__Cr_new_0c043()
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, phase_zone: *mut Zone, input_graph: *const Graph) {
        (*this).phase_zone_ = phase_zone;
        (*this).input_graph_ = input_graph;
        DemandedByteAnalysis::ctor(&raw mut (*this).demanded_byte_analysis_, (*this).phase_zone_, (*this).input_graph_);
        (*this).use_map_ = std::ptr::null_mut::<Simd128UseMap>();
        SmallZoneVector::<WasmShuffleAnalyzer_ShuffleWindow, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).shuffles_to_shift_,
            (*this).phase_zone_,
        );
        SmallZoneVector::<WasmShuffleAnalyzer_ShuffleWindow, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).shuffles_to_read_shifted_,
            (*this).phase_zone_,
        );
        ZoneUnorderedMap_const_LoadOp_ptr_f9fd::ctor_Zone_ptr(
            &raw mut (*this).load_lane_candidates_,
            (*this).phase_zone_,
            0,
        );
        ZoneUnorderedMap_909e::ctor_Zone_ptr(&raw mut (*this).load_lanes_, (*this).phase_zone_, 0);
        SmallZoneVector::<*const Simd128ShuffleOp, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).even_64x2_shuffles_,
            (*this).phase_zone_,
        );
        SmallZoneVector::<*const Simd128ShuffleOp, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).odd_64x2_shuffles_,
            (*this).phase_zone_,
        );
        SmallZoneVector::<*const Simd128ShuffleOp, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).even_32x4_shuffles_,
            (*this).phase_zone_,
        );
        SmallZoneVector::<*const Simd128ShuffleOp, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).odd_32x4_shuffles_,
            (*this).phase_zone_,
        );
        SmallZoneVector::<*const Simd128ShuffleOp, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).even_16x8_shuffles_,
            (*this).phase_zone_,
        );
        SmallZoneVector::<*const Simd128ShuffleOp, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).odd_16x8_shuffles_,
            (*this).phase_zone_,
        );
        SmallZoneVector::<*const Simd128ShuffleOp, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).even_8x16_shuffles_,
            (*this).phase_zone_,
        );
        SmallZoneVector::<*const Simd128ShuffleOp, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).odd_8x16_shuffles_,
            (*this).phase_zone_,
        );
        <base_SmallVector_fb147<WasmShuffleAnalyzer_DeinterleaveLoadCandidate, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).deinterleave_load_candidates_,
        );
        ZoneUnorderedSet_OpIndex::ctor(&raw mut (*this).dot_candidate_nodes_, (*this).phase_zone_, 0);
        <base_SmallVector_fb147<WasmShuffleAnalyzer_DotCandidate, 4>>::ctor::<{ base_kInlineSize_b0ac7 }>(
            &raw mut (*this).dot_candidates_,
        );
        <base_SmallVector_fb147<WasmShuffleAnalyzer_NarrowShuffleCandidate, 4>>::ctor::<{ base_kInlineSize_b0ac7 }>(
            &raw mut (*this).narrow_shuffle_candidates_,
        );
    }

    #[inline]
    pub unsafe fn ShouldReduce(this: *const Self) -> bool {
        !ZoneVector_37e7::empty(DemandedByteAnalysis::demanded_bytes(&raw const (*this).demanded_byte_analysis_))
            || !<base_SmallVector_fb147<WasmShuffleAnalyzer_DotCandidate, 4>>::empty(&raw const (*this).dot_candidates_)
            || !<base_SmallVector_fb147<WasmShuffleAnalyzer_NarrowShuffleCandidate, 4>>::empty(
                &raw const (*this).narrow_shuffle_candidates_,
            )
            || !<base_SmallVector_fb147<WasmShuffleAnalyzer_DeinterleaveLoadCandidate, 8>>::empty(
                &raw const (*this).deinterleave_load_candidates_,
            )
            || !unordered_map_const_LoadOp_ptr_bb07::empty(&raw const (*this).load_lane_candidates_.base)
            || !base_SmallVector_cb3a9::<WasmShuffleAnalyzer_ShuffleWindow, 8>::empty(
                &raw const (*this).shuffles_to_read_shifted_.base,
            )
            || !base_SmallVector_cb3a9::<WasmShuffleAnalyzer_ShuffleWindow, 8>::empty(
                &raw const (*this).shuffles_to_shift_.base,
            )
    }

    #[inline]
    pub unsafe fn ops_to_reduce(this: *const Self) -> *const ZoneVector_37e7 {
        DemandedByteAnalysis::demanded_bytes(&raw const (*this).demanded_byte_analysis_)
    }

    #[inline]
    pub unsafe fn GetDemandedBytes(this: *const Self, op: *const Operation) -> DemandedBytes {
        let range_1 = Self::ops_to_reduce(this);
        for at_1 in rt::each(ZoneVector_37e7::begin_const(range_1), ZoneVector_37e7::end_const(range_1)) {
            let parts = at_1;
            let narrow_op = &raw const (*parts).first;
            let bytes = &raw const (*parts).second;
            if op == *narrow_op {
                return *bytes;
            }
        }
        DemandedBytes::All()
    }

    #[inline]
    pub unsafe fn AddLoadLaneCandidate(this: *mut Self, load: *const LoadOp, replace: *const Simd128ReplaceLaneOp) {
        *unordered_map_const_LoadOp_ptr_bb07::op_index_LoadOp_ptr_ref(
            &raw mut (*this).load_lane_candidates_.base,
            &raw const load,
        ) = replace;
    }

    #[inline]
    pub unsafe fn IsLoadLaneCandidate(
        this: *mut Self,
        op: *const LoadOp,
    ) -> __Cr_optional_15d95<*const Simd128ReplaceLaneOp> {
        let it =
            unordered_map_const_LoadOp_ptr_bb07::__Cr_find_T_e29e3(&raw mut (*this).load_lane_candidates_.base, &{
                op
            });
        if !__Cr_op_eq_T_T_95895::<*const LoadOp, *const Simd128ReplaceLaneOp>(
            it,
            unordered_map_const_LoadOp_ptr_bb07::end(&raw mut (*this).load_lane_candidates_.base),
        ) {
            return __Cr_optional_15d95::<*const Simd128ReplaceLaneOp>::__Cr_new_T_389_124fd((*it.op_arrow()).second);
        }
        __Cr_optional_15d95::<*const Simd128ReplaceLaneOp>::__Cr_new_686c3()
    }

    #[inline]
    pub unsafe fn GetMergedLoadReplaceLane(
        this: *mut Self,
        op: *const Simd128ReplaceLaneOp,
    ) -> __Cr_optional_15d95<OpIndex> {
        let it = unordered_map_ab8d::__Cr_find_T_e29e3(&raw mut (*this).load_lanes_.base, &{ op });
        if !__Cr_op_eq_T_T_95895::<*const Simd128ReplaceLaneOp, OpIndex>(
            it,
            unordered_map_ab8d::end(&raw mut (*this).load_lanes_.base),
        ) {
            return __Cr_optional_15d95::<OpIndex>::__Cr_new_T_389_124fd((*it.op_arrow()).second);
        }
        __Cr_optional_15d95::<OpIndex>::__Cr_new_0c043()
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
            base_SmallVector_cb3a9::<WasmShuffleAnalyzer_ShuffleWindow, 8>::begin_const(
                &raw const (*this).shuffles_to_shift_.base,
            ),
            base_SmallVector_cb3a9::<WasmShuffleAnalyzer_ShuffleWindow, 8>::end_const(
                &raw const (*this).shuffles_to_shift_.base,
            ),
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
    pub unsafe fn shuffles_to_shift(this: *const Self) -> *const SmallZoneVector<WasmShuffleAnalyzer_ShuffleWindow, 8> {
        &raw const (*this).shuffles_to_shift_
    }

    #[inline]
    pub unsafe fn shuffles_to_read_shifted(
        ret: *mut SmallZoneVector<WasmShuffleAnalyzer_ShuffleWindow, 8>,
        this: *const Self,
    ) {
        SmallZoneVector::<WasmShuffleAnalyzer_ShuffleWindow, 8>::ctor_SmallZoneVector_ShuffleWindow_8_ref(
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
        shuffles: *const SmallZoneVector<*const Simd128ShuffleOp, 8>,
    ) -> __Cr_optional_15d95<*const Simd128ShuffleOp> {
        for shuffle in rt::values(
            base_SmallVector_cb3a9::<*const Simd128ShuffleOp, 8>::begin_const(
                shuffles as *const base_SmallVector_cb3a9<*const Simd128ShuffleOp, 8>,
            ),
            base_SmallVector_cb3a9::<*const Simd128ShuffleOp, 8>::end_const(
                shuffles as *const base_SmallVector_cb3a9<*const Simd128ShuffleOp, 8>,
            ),
        ) {
            let shuffle_left = Operation::Cast_const::<LoadOp>(Graph::Get_const(
                Self::input_graph(this),
                Simd128ShuffleOp::left(shuffle).base,
            ));
            let shuffle_right = Operation::Cast_const::<LoadOp>(Graph::Get_const(
                Self::input_graph(this),
                Simd128ShuffleOp::right(shuffle).base,
            ));
            if shuffle_left == left && shuffle_right == right {
                return __Cr_optional_15d95::<*const Simd128ShuffleOp>::__Cr_new_T_389_124fd(shuffle);
            }
        }
        __Cr_optional_15d95::<*const Simd128ShuffleOp>::__Cr_new_686c3()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmShuffleReducer_c6d1 {
    pub base: EmitProjectionReducer_44f1,
    pub analyzer_: *mut WasmShuffleAnalyzer,
    pub combined_loads_: base_SmallVector_fb147<WasmShuffleReducer_c6d1_DeinterleaveLoad, 8>,
    pub deinterleave_load_shuffles_: base_SmallVector_fb147<WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle, 8>,
}

impl WasmShuffleReducer_c6d1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_44f1::turboshaft_ctor_e756c(this as *mut EmitProjectionReducer_44f1);
        (*this).analyzer_ = std::ptr::null_mut::<WasmShuffleAnalyzer>();
        <base_SmallVector_fb147<WasmShuffleReducer_c6d1_DeinterleaveLoad, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).combined_loads_,
        );
        <base_SmallVector_fb147<WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).deinterleave_load_shuffles_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <base_SmallVector_fb147<WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle, 8>>::base_dtor_3888b(
            &raw mut (*this).deinterleave_load_shuffles_,
        );
        <base_SmallVector_fb147<WasmShuffleReducer_c6d1_DeinterleaveLoad, 8>>::base_dtor_3888b(
            &raw mut (*this).combined_loads_,
        );
        EmitProjectionReducer_44f1::turboshaft_dtor_1f635(this as *mut EmitProjectionReducer_44f1);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_WasmShuffleReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut Assembler_GraphVisitor_WasmShuffleReducer
    }

    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        let data = Assembler_GraphVisitor_WasmShuffleReducer::data(Self::Asm(this));
        if PipelineData::has_wasm_shuffle_analyzer(data) {
            (*this).analyzer_ = PipelineData::wasm_shuffle_analyzer(data);
        } else {
            let phase_zone = Assembler_GraphVisitor_WasmShuffleReducer::phase_zone(Self::Asm(this));
            (*this).analyzer_ = Zone::New_WasmShuffleAnalyzer(
                phase_zone,
                phase_zone,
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
            if maybe_dot.__Cr_to_bool_const_b2e93() {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_922e>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_ce805(&raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(GraphVisitor::<Self>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_e02c8(&raw mut (*Self::Asm(this)).base_GraphVisitor_1be8, (*__Cr_optional_15d95::<WasmShuffleAnalyzer_DotCandidate>::__Cr_op_arrow_020a9(&raw mut maybe_dot)).left, -1)), V::<WordWithBits<128>>::new_OpIndex(GraphVisitor::<Self>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_e02c8(&raw mut (*Self::Asm(this)).base_GraphVisitor_1be8, (*__Cr_optional_15d95::<WasmShuffleAnalyzer_DotCandidate>::__Cr_op_arrow_020a9(&raw mut maybe_dot)).right, -1)), simd128_binop_op_kind::kI32x4DotI8x16S).base;
            }
            let maybe_shuffle = WasmShuffleAnalyzer::GetNarrowShuffleCandidate((*this).analyzer_, ig_index);
            if __Cr_optional_15d95::<WasmShuffleAnalyzer_NarrowShuffleCandidate>::__Cr_to_bool_const_7821f(
                &raw const maybe_shuffle,
            ) {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_922e>>::Simd128Shuffle_array_u8_16_ref(&raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(GraphVisitor::<Self>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_e02c8(&raw mut (*Self::Asm(this)).base_GraphVisitor_1be8, (*__Cr_optional_15d95::<WasmShuffleAnalyzer_NarrowShuffleCandidate>::__Cr_op_arrow_const_ae4a1(&raw const maybe_shuffle)).left, -1)), V::<WordWithBits<128>>::new_OpIndex(GraphVisitor::<Self>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_e02c8(&raw mut (*Self::Asm(this)).base_GraphVisitor_1be8, (*__Cr_optional_15d95::<WasmShuffleAnalyzer_NarrowShuffleCandidate>::__Cr_op_arrow_const_ae4a1(&raw const maybe_shuffle)).right, -1)), simd128_shuffle_op_kind::kI8x16, (*__Cr_optional_15d95::<WasmShuffleAnalyzer_NarrowShuffleCandidate>::__Cr_op_arrow_const_ae4a1(&raw const maybe_shuffle)).shuffle).base;
            }
        }
        UniformReducerAdapter_c9da::turboshaft_ReduceInputGraphSimd128Binop_OpIndex_Simd128BinopOp_ref_a7f74(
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
            if load_lane.__Cr_to_bool_const_b2e93() {
                return *__Cr_optional_15d95::<OpIndex>::__Cr_value_f7c19(&raw mut load_lane);
            }
        }
        UniformReducerAdapter_c9da::turboshaft_ReduceInputGraphSimd128ReplaceLane_OpIndex_Simd128ReplaceLaneOp_ref_c07ab(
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
            if maybe_replace_lane.__Cr_to_bool_const_b2e93() {
                let replace_lane =
                    *__Cr_optional_15d95::<*const Simd128ReplaceLaneOp>::__Cr_value_f7c19(&raw mut maybe_replace_lane);
                let og_into = GraphVisitor::<Self>::MapToNewGraph_1_Simd128(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8,
                    Simd128ReplaceLaneOp::into(replace_lane),
                    -1,
                )
                .base;
                if og_into.valid() {
                    let base = V::<WordWithBits<64>>::new_OpIndex(
                        GraphVisitor::<Self>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_e02c8(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8,
                            LoadOp::base(load),
                            -1,
                        ),
                    );
                    let mut index: V<WordWithBits<64>>;
                    if LoadOp::index(load).has_value() {
                        index = V::<WordWithBits<64>>::new_OpIndex(
                            GraphVisitor::<Self>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_e02c8(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8,
                                LoadOp::index(load).value(),
                                -1,
                            ),
                        );
                        if (*load).offset != 0 {
                            index = AssemblerOpInterface::<ReducerBase<GraphEmitter_922e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_29fa1(&raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(index), ConstOrV_Word64_usize::new((*load).offset as usize));
                        }
                    } else {
                        index = AssemblerOpInterface::<ReducerBase<GraphEmitter_922e>>::turboshaft_IntPtrConstant_isize_4f5e0(&raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base, (*load).offset as isize);
                    }
                    let lane_kind = Simd128LaneMemoryOp::LaneKindFromBytes((*load).loaded_rep.SizeInBytes());
                    let load_lane = AssemblerOpInterface::<ReducerBase<GraphEmitter_922e>>::turboshaft_Simd128LaneMemory_V_Word64_V_Word64_V_Simd128_Mode_Kind_LaneKind__c881f(&raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base, base, index, V::<WordWithBits<128>>::new_OpIndex(og_into), simd128_lane_memory_op_mode::kLoad, (*load).kind, lane_kind, (*replace_lane).lane, 0);
                    WasmShuffleAnalyzer::RecordLoadLane((*this).analyzer_, replace_lane, load_lane);
                    return load_lane;
                }
            }
        }
        UniformReducerAdapter_c9da::turboshaft_ReduceInputGraphLoad_OpIndex_LoadOp_ref_8fa5a(
            this as *mut UniformReducerAdapter_c9da,
            ig_index,
            load,
        )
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
            let og_left = GraphVisitor::<Self>::turboshaft_MapToNewGraph_T_i32_263_b49e1::<WordWithBits<128>>(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8,
                Simd128ShuffleOp::left(shuffle),
                -1,
            );
            let og_right = GraphVisitor::<Self>::turboshaft_MapToNewGraph_T_i32_263_b49e1::<WordWithBits<128>>(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8,
                Simd128ShuffleOp::right(shuffle),
                -1,
            );
            let mut shuffle_bytes = __Cr_array_b7f31::<u8, 16> { __elems_: [0; 16] };
            __Cr_copy_T_T_T_128_0edff::<u8>(
                __Cr_array_b7f31::<u8, 16>::begin_const(&raw const (*shuffle).shuffle),
                __Cr_array_b7f31::<u8, 16>::end_const(&raw const (*shuffle).shuffle),
                __Cr_array_b7f31::<u8, 16>::begin(&raw mut shuffle_bytes),
            );
            let demanded_bytes =
                WasmShuffleAnalyzer::GetDemandedBytes((*this).analyzer_, &raw const (*shuffle).base.base.base);
            let mut emit_new_shuffle = !demanded_bytes.IsLow(kSimd128Size as u8);
            // For the shuffles that have shifted shuffles as operands, we need to
            // update the shuffle to read from the LSBs.
            {
                rt::local!(range_1, SmallZoneVector<WasmShuffleAnalyzer_ShuffleWindow, 8>);
                WasmShuffleAnalyzer::shuffles_to_read_shifted(range_1, (*this).analyzer_);
                for shuffle_window in rt::each(
                    base_SmallVector_cb3a9::<WasmShuffleAnalyzer_ShuffleWindow, 8>::begin_const(
                        range_1 as *const base_SmallVector_cb3a9<WasmShuffleAnalyzer_ShuffleWindow, 8>,
                    ),
                    base_SmallVector_cb3a9::<WasmShuffleAnalyzer_ShuffleWindow, 8>::end_const(
                        range_1 as *const base_SmallVector_cb3a9<WasmShuffleAnalyzer_ShuffleWindow, 8>,
                    ),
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
            let range_2 = WasmShuffleAnalyzer::shuffles_to_shift((*this).analyzer_);
            for shuffle_window in rt::each(
                base_SmallVector_cb3a9::<WasmShuffleAnalyzer_ShuffleWindow, 8>::begin_const(
                    range_2 as *const base_SmallVector_cb3a9<WasmShuffleAnalyzer_ShuffleWindow, 8>,
                ),
                base_SmallVector_cb3a9::<WasmShuffleAnalyzer_ShuffleWindow, 8>::end_const(
                    range_2 as *const base_SmallVector_cb3a9<WasmShuffleAnalyzer_ShuffleWindow, 8>,
                ),
            ) {
                if (*shuffle_window).shuffle() == shuffle {
                    (*shuffle_window).Shift(&raw mut shuffle_bytes);
                    emit_new_shuffle = true;
                }
            }
            if emit_new_shuffle {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_922e>>::turboshaft_Simd128Shuffle_V_Simd128_V_Simd128_Kind_u8_ptr_8a332(&raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base.base, og_left, og_right, demanded_bytes.GetShuffleKind(), __Cr_array_b7f31::<u8, 16>::data(&raw mut shuffle_bytes)).base;
            }
        }
        UniformReducerAdapter_c9da::turboshaft_ReduceInputGraphSimd128Shuffle_OpIndex_Simd128ShuffleOp_ref_b6240(
            this as *mut UniformReducerAdapter_c9da,
            ig_index,
            shuffle,
        )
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
