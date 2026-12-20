// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/use-map.cc, src/compiler/turboshaft/use-map.h

use crate::src::base::vector::Vector_const_OpIndex;
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::operations::{Operation, PhiOp};
use crate::src::compiler::turboshaft::representations::{
    MaybeRegisterRepresentation, RegisterRepresentation, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::FixedOpIndexSidetable_PerOperationUses;
use crate::src::copies::base::iterator::iterator_range_OpIndexIterator;
use crate::src::copies::lib::__utility::pair::{get_0_OpIndex_OpIndex, get_1_OpIndex_OpIndex};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneVector_MaybeRegisterRepresentation, ZoneVector_OpIndex, ZoneVector_ZoneVector_OpIndex,
    ZoneVector_pair_OpIndex_OpIndex,
};

impl UseMap {
    pub unsafe fn ctor_fn(
        this: *mut Self,
        graph: *const Graph,
        mut zone: *mut Zone,
        filter: Option<unsafe fn(*const Graph, *const Operation, *mut Zone) -> bool>,
    ) {
        (*this).table_ = FixedOpIndexSidetable_PerOperationUses::new(Graph::op_id_count(graph) as usize, zone, graph);
        (*this).uses_ = ZoneVector_OpIndex::new(zone);
        (*this).saturated_uses_ = ZoneVector_ZoneVector_OpIndex::new(zone);
        let mut delayed_phi_uses = ZoneVector_pair_OpIndex_OpIndex::new(zone);
        // We preallocate for 2 uses per operation.
        ZoneVector_OpIndex::reserve(&raw mut (*this).uses_, Graph::op_id_count(graph).wrapping_mul(2) as usize);
        // We skip {offset:0} to use {offset == 0} as uninitialized.
        let mut offset: u32 = 1;
        let mut index: u32 = 0;
        while index < Graph::block_count(graph) {
            let block_index = BlockIndex::new_u32(index);
            let block: *const Block = Graph::Get_BlockIndex_const(graph, block_index);
            let block_ops = Graph::OperationIndices(graph, block);
            let mut begin_1 = iterator_range_OpIndexIterator::begin(&raw const block_ops);
            let end_1 = iterator_range_OpIndexIterator::end(&raw const block_ops);
            while begin_1.op_ne(end_1) {
                'next: {
                    let mut op_index: OpIndex = begin_1.op_deref();
                    let op: *const Operation = Graph::Get_const(graph, op_index);
                    // MakeTupleOp is a synthetic meta-operation that cannot have uses and is
                    // excluded from saturated_use_count (see Graph::IncrementInputUses). Skip
                    // it completely so UseMap neither allocates table entries for it nor
                    // records its inputs as used.
                    if Operation::Is_MakeTupleOp(op) {
                        break 'next;
                    }
                    if (*op).saturated_use_count.IsSaturated() {
                        (*FixedOpIndexSidetable_PerOperationUses::op_index(&raw mut (*this).table_, op_index)).offset =
                            (ZoneVector_ZoneVector_OpIndex::size(&raw const (*this).saturated_uses_) as i32)
                                .wrapping_neg()
                                .wrapping_sub(1);
                        ZoneVector_ZoneVector_OpIndex::emplace_back_Zone_ptr_ref(
                            &raw mut (*this).saturated_uses_,
                            &raw mut zone,
                        );
                        ZoneVector_OpIndex::reserve(
                            ZoneVector_ZoneVector_OpIndex::back(&raw mut (*this).saturated_uses_),
                            u8::MAX as usize,
                        );
                    } else {
                        (*FixedOpIndexSidetable_PerOperationUses::op_index(&raw mut (*this).table_, op_index)).offset =
                            offset as i32;
                        offset = offset.wrapping_add((*op).saturated_use_count.GetUnsaturated() as u32);
                        ZoneVector_OpIndex::resize(&raw mut (*this).uses_, offset as usize);
                    }
                    if rt::known(filter)(graph, op, zone) {
                        break 'next;
                    }
                    if Block::IsLoop(block) {
                        let phi = Operation::TryCast_PhiOp(op);
                        if !phi.is_null() {
                            Self::AddUse(this, graph, PhiOp::forward_edge(phi).base, op_index);
                            // Delay back edge of loop Phis.
                            ZoneVector_pair_OpIndex_OpIndex::emplace_back_V_Any_OpIndex_ref(
                                &raw mut delayed_phi_uses,
                                &mut PhiOp::back_edge(phi),
                                &raw mut op_index,
                            );
                            break 'next;
                        }
                    }
                    // Add uses.
                    let range_2 = Operation::inputs(op);
                    for input_index in rt::values(range_2.begin(), range_2.end()) {
                        Self::AddUse(this, graph, input_index, op_index);
                    }
                }
                Graph_OpIndexIterator::op_inc(&raw mut begin_1);
            }
            index = index.wrapping_add(1);
        }
        for at_3 in rt::each(
            ZoneVector_pair_OpIndex_OpIndex::begin(&raw mut delayed_phi_uses),
            ZoneVector_pair_OpIndex_OpIndex::end(&raw mut delayed_phi_uses),
        ) {
            let mut parts = *at_3;
            let input_index: *mut OpIndex = get_0_OpIndex_OpIndex(&raw mut parts);
            let mut op_index: *mut OpIndex = get_1_OpIndex_OpIndex(&raw mut parts);
            Self::AddUse(this, graph, *input_index, *op_index);
        }
    }

    pub unsafe fn uses(this: *const Self, index: OpIndex) -> Vector_const_OpIndex {
        let offset = (*FixedOpIndexSidetable_PerOperationUses::op_index_const(&raw const (*this).table_, index)).offset;
        let count = (*FixedOpIndexSidetable_PerOperationUses::op_index_const(&raw const (*this).table_, index)).count;
        if offset > 0 {
            Vector_const_OpIndex::new_OpIndex_ptr(
                ZoneVector_OpIndex::data_const(&raw const (*this).uses_).offset(offset as isize),
                count as usize,
            )
        } else {
            Vector_const_OpIndex::new_OpIndex_ptr(
                ZoneVector_OpIndex::data_const(ZoneVector_ZoneVector_OpIndex::op_index_const(
                    &raw const (*this).saturated_uses_,
                    offset.wrapping_neg().wrapping_sub(1) as usize,
                )),
                count as usize,
            )
        }
    }

    pub unsafe fn AddUse(this: *mut Self, graph: *const Graph, node: OpIndex, mut use_: OpIndex) {
        let input_offset = (*FixedOpIndexSidetable_PerOperationUses::op_index(&raw mut (*this).table_, node)).offset;
        let input_count: *mut u32 =
            &raw mut (*FixedOpIndexSidetable_PerOperationUses::op_index(&raw mut (*this).table_, node)).count;
        if input_offset > 0 {
            *ZoneVector_OpIndex::op_index(
                &raw mut (*this).uses_,
                (input_offset as u32).wrapping_add(*input_count) as usize,
            ) = use_;
        } else {
            let uses: *mut ZoneVector_OpIndex = ZoneVector_ZoneVector_OpIndex::op_index(
                &raw mut (*this).saturated_uses_,
                input_offset.wrapping_neg().wrapping_sub(1) as usize,
            );
            ZoneVector_OpIndex::emplace_back_OpIndex_ref(uses, &raw mut use_);
        }
        *input_count = (*input_count).wrapping_add(1);
    }
}

// UseMap computes uses of all operations of the given turboshaft graph. It
// provides a mapping from `OpIndex` to its `uses`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UseMap {
    pub table_: FixedOpIndexSidetable_PerOperationUses,
    pub uses_: ZoneVector_OpIndex,
    pub saturated_uses_: ZoneVector_ZoneVector_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UseMap_PerOperationUses {
    // We encode offsets as follows:
    // offset < 0: -offset-1 indexes into {saturated_uses_}.
    // offset = 0: definition not visited yet.
    // offset > 0: offset indexes into {uses_}.
    pub offset: i32,
    pub count: u32,
}

impl UseMap_PerOperationUses {
    #[inline]
    pub unsafe fn new() -> Self { Self { offset: 0, count: 0 } }
}

impl UseMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *const Graph, zone: *mut Zone) {
        Self::ctor_fn(this, graph, zone, UseMap_ctor_Lambda::to_fn(&UseMap_ctor_Lambda { _empty: 0 }));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UseMap_ctor_Lambda {
    pub _empty: u8,
}

impl UseMap_ctor_Lambda {
    #[inline]
    pub unsafe fn __invoke(graph: *const Graph, op: *const Operation, zone: *mut Zone) -> bool {
        Self::call(std::ptr::null::<Self>(), graph, op, zone)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const Graph, *const Operation, *mut Zone) -> bool> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, graph: *const Graph, op: *const Operation, zone: *mut Zone) -> bool { false }
}

// Simd128UseMap computes uses of revectorizable Simd128 operations of the given
// turboshaft graph and skips other operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Simd128UseMap {
    pub base: UseMap,
}

impl Simd128UseMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *const Graph, zone: *mut Zone) {
        UseMap::ctor_fn(
            this as *mut UseMap,
            graph,
            zone,
            Simd128UseMap_ctor_Lambda::to_fn(&Simd128UseMap_ctor_Lambda { _empty: 0 }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Simd128UseMap_ctor_Lambda {
    pub _empty: u8,
}

impl Simd128UseMap_ctor_Lambda {
    #[inline]
    pub unsafe fn __invoke(graph: *const Graph, op: *const Operation, zone: *mut Zone) -> bool {
        Self::call(std::ptr::null::<Self>(), graph, op, zone)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const Graph, *const Operation, *mut Zone) -> bool> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, graph: *const Graph, op: *const Operation, zone: *mut Zone) -> bool {
        let has_revectorizable_simd128_output = Simd128UseMap_ctor_Lambda_call_Lambda { _empty: 0 };
        if Simd128UseMap_ctor_Lambda_call_Lambda::call(&raw const has_revectorizable_simd128_output, op) {
            return false;
        }
        // Identify input_reps of ReturnOp and FrameStateOp (which don't
        // track inputs_rep, except for the Word32 popcount input of
        // ReturnOp).
        if !Operation::TryCast_ReturnOp_const(op).is_null() || !Operation::TryCast_FrameStateOp_const(op).is_null() {
            let range_1 = Operation::inputs(op);
            for input in rt::values(range_1.begin(), range_1.end()) {
                let input_op: *const Operation = Graph::Get_const(graph, input);
                if Simd128UseMap_ctor_Lambda_call_Lambda::call(&raw const has_revectorizable_simd128_output, input_op) {
                    return false;
                }
            }
            return true;
        }
        let mut storage = ZoneVector_MaybeRegisterRepresentation::new(zone);
        let range_2 = Operation::inputs_rep(op, &raw mut storage);
        for rep in rt::values(range_2.begin(), range_2.end()) {
            if op_eq_MaybeRegisterRepresentation(rep, MaybeRegisterRepresentation::Simd128()) {
                return false;
            }
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Simd128UseMap_ctor_Lambda_call_Lambda {
    pub _empty: u8,
}

impl Simd128UseMap_ctor_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, op: *const Operation) -> bool {
        // Revectorizable Simd128 operations only have single output.
        Operation::outputs_rep(op).size() == 1
            && op_eq_MaybeRegisterRepresentation(
                (*Operation::outputs_rep(op).op_index(0)).base,
                RegisterRepresentation::Simd128().base,
            )
    }
}
