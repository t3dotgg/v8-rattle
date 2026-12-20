// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/use-map.cc, src/compiler/turboshaft/use-map.h

use crate::experimental::redline::fast::scope::New;
use crate::lib::utility::pair;
use crate::src::base::iterator::iterator_range;
use crate::src::base::vector::ConstVector;
use crate::src::compiler::turboshaft::graph::{Block, Graph, OpIndexIterator};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::operations::{FrameStateOp, MakeTupleOp, Operation, OperationT, PhiOp, ReturnOp};
use crate::src::compiler::turboshaft::representations::{MaybeRegisterRepresentation, RegisterRepresentation, eq};
use crate::src::compiler::turboshaft::sidetable::FixedOpIndexSidetable;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneVector, ZoneVectorOpIndexPairOpIndex};

/// UseMap computes uses of all operations of the given turboshaft graph. It
/// provides a mapping from `OpIndex` to its `uses`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UseMap {
    pub table: FixedOpIndexSidetable<PerOperationUses>,
    pub uses: ZoneVector<OpIndex>,
    pub saturated_uses: ZoneVector<ZoneVector<OpIndex>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerOperationUses {
    /// We encode offsets as follows:
    /// offset < 0: -offset-1 indexes into {saturated_uses}.
    /// offset = 0: definition not visited yet.
    /// offset > 0: offset indexes into {uses}.
    pub offset: i32,
    pub count: u32,
}

impl PerOperationUses {
    #[inline]
    pub unsafe fn new() -> Self { Self { offset: 0, count: 0 } }
}

impl UseMap {
    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *const Graph, zone: *mut Zone) {
        Self::construct_with_filter(this, graph, zone, UseMapClosure::to_fn(&UseMapClosure { _empty: 0 }));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UseMapClosure {
    pub _empty: u8,
}

impl UseMapClosure {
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

impl New for PerOperationUses {
    #[inline(always)]
    unsafe fn new() -> Self { PerOperationUses::new() }
}

/// Simd128UseMap computes uses of revectorizable Simd128 operations of the given
/// turboshaft graph and skips other operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Simd128UseMap {
    pub base: UseMap,
}

impl Simd128UseMap {
    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *const Graph, zone: *mut Zone) {
        UseMap::construct_with_filter(
            this as *mut UseMap,
            graph,
            zone,
            Simd128UseMapClosure::to_fn(&Simd128UseMapClosure { _empty: 0 }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Simd128UseMapClosure {
    pub _empty: u8,
}

impl Simd128UseMapClosure {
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
        let has_revectorizable_simd128_output = Simd128UseMapClosure_2 { _empty: 0 };
        if Simd128UseMapClosure_2::call(&raw const has_revectorizable_simd128_output, op) {
            return false;
        }
        // Identify input_reps of ReturnOp and FrameStateOp (which don't
        // track inputs_rep, except for the Word32 popcount input of
        // ReturnOp).
        if !Operation::try_cast::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>(op).is_null()
            || !Operation::try_cast::<FrameStateOp, { OperationT::<FrameStateOp>::OPCODE as u8 }>(op).is_null()
        {
            let range = Operation::inputs(op);
            for input in rt::values(range.begin(), range.end()) {
                let input_op = Graph::get(graph, input);
                if Simd128UseMapClosure_2::call(&raw const has_revectorizable_simd128_output, input_op) {
                    return false;
                }
            }
            return true;
        }
        let mut storage = ZoneVector::<MaybeRegisterRepresentation>::new(zone);
        let range = Operation::inputs_rep(op, &raw mut storage);
        for rep in rt::values(range.begin(), range.end()) {
            if eq(rep, MaybeRegisterRepresentation::simd128()) {
                return false;
            }
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Simd128UseMapClosure_2 {
    pub _empty: u8,
}

impl Simd128UseMapClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, op: *const Operation) -> bool {
        // Revectorizable Simd128 operations only have single output.
        Operation::outputs_rep(op).size() == 1
            && eq((*Operation::outputs_rep(op).index(0)).base, RegisterRepresentation::simd128().base)
    }
}

impl UseMap {
    pub unsafe fn construct_with_filter(
        this: *mut Self,
        graph: *const Graph,
        mut zone: *mut Zone,
        filter: Option<unsafe fn(*const Graph, *const Operation, *mut Zone) -> bool>,
    ) {
        (*this).table = FixedOpIndexSidetable::<PerOperationUses>::new(Graph::op_id_count(graph) as usize, zone, graph);
        (*this).uses = ZoneVector::<OpIndex>::new(zone);
        (*this).saturated_uses = ZoneVector::<ZoneVector<OpIndex>>::new(zone);
        let mut delayed_phi_uses = ZoneVectorOpIndexPairOpIndex::new(zone);
        // We preallocate for 2 uses per operation.
        ZoneVector::<OpIndex>::reserve(&raw mut (*this).uses, Graph::op_id_count(graph).wrapping_mul(2) as usize);
        // We skip {offset:0} to use {offset == 0} as uninitialized.
        let mut offset: u32 = 1;
        let mut index: u32 = 0;
        while index < Graph::block_count(graph) {
            let block_index = BlockIndex::with_id(index);
            let block = Graph::get_block_index_const(graph, block_index);
            let block_ops = Graph::operation_indices(graph, block);
            let mut begin = iterator_range::<OpIndexIterator>::begin_2(&raw const block_ops);
            let end = iterator_range::<OpIndexIterator>::end_2(&raw const block_ops);
            while begin.ne(end) {
                'next: {
                    let mut op_index = begin.deref();
                    let op = Graph::get(graph, op_index);
                    // MakeTupleOp is a synthetic meta-operation that cannot have uses and is
                    // excluded from saturated_use_count (see Graph::increment_input_uses). Skip
                    // it completely so UseMap neither allocates table entries for it nor
                    // records its inputs as used.
                    if Operation::is::<{ OperationT::<MakeTupleOp>::OPCODE as u8 }>(op) {
                        break 'next;
                    }
                    // When we see a definition, we allocate space in the {uses}.
                    if (*op).saturated_use_count.is_saturated() {
                        (*FixedOpIndexSidetable::<PerOperationUses>::index(&raw mut (*this).table, op_index)).offset =
                            (ZoneVector::<ZoneVector<OpIndex>>::size(&raw const (*this).saturated_uses) as i32)
                                .wrapping_neg()
                                .wrapping_sub(1);
                        ZoneVector::<ZoneVector<OpIndex>>::emplace_back_op_index_zone_vector(
                            &raw mut (*this).saturated_uses,
                            &raw mut zone,
                        );
                        ZoneVector::<OpIndex>::reserve(
                            ZoneVector::<ZoneVector<OpIndex>>::back(&raw mut (*this).saturated_uses),
                            u8::MAX as usize,
                        );
                    } else {
                        (*FixedOpIndexSidetable::<PerOperationUses>::index(&raw mut (*this).table, op_index)).offset =
                            offset as i32;
                        offset = offset.wrapping_add((*op).saturated_use_count.get_unsaturated() as u32);
                        ZoneVector::<OpIndex>::resize_usize_3(&raw mut (*this).uses, offset as usize);
                    }
                    if rt::known(filter)(graph, op, zone) {
                        break 'next;
                    }
                    if Block::is_loop(block) {
                        let phi = Operation::try_cast::<PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>(op);
                        if !phi.is_null() {
                            Self::add_use(this, graph, PhiOp::forward_edge(phi).base, op_index);
                            // Delay back edge of loop Phis.
                            ZoneVectorOpIndexPairOpIndex::emplace_back_op_index_ref(
                                &raw mut delayed_phi_uses,
                                &mut PhiOp::back_edge(phi),
                                &raw mut op_index,
                            );
                            break 'next;
                        }
                    }
                    // Add uses.
                    let range = Operation::inputs(op);
                    for input_index in rt::values(range.begin(), range.end()) {
                        Self::add_use(this, graph, input_index, op_index);
                    }
                }
                OpIndexIterator::inc(&raw mut begin);
            }
            index += 1;
        }
        for at_3 in rt::each(
            ZoneVectorOpIndexPairOpIndex::begin(&raw mut delayed_phi_uses),
            ZoneVectorOpIndexPairOpIndex::end(&raw mut delayed_phi_uses),
        ) {
            let pair { first: input_index, second: mut op_index } = *at_3;
            Self::add_use(this, graph, input_index, op_index);
        }
    }

    pub unsafe fn uses(this: *const Self, index: OpIndex) -> ConstVector<OpIndex> {
        let offset = (*FixedOpIndexSidetable::<PerOperationUses>::index_const(&raw const (*this).table, index)).offset;
        let count = (*FixedOpIndexSidetable::<PerOperationUses>::index_const(&raw const (*this).table, index)).count;
        if offset > 0 {
            ConstVector::<OpIndex>::with_data(
                ZoneVector::<OpIndex>::data_const(&raw const (*this).uses).offset(offset as isize),
                count as usize,
            )
        } else {
            ConstVector::<OpIndex>::with_data(
                ZoneVector::<OpIndex>::data_const(ZoneVector::<ZoneVector<OpIndex>>::index_const(
                    &raw const (*this).saturated_uses,
                    offset.wrapping_neg().wrapping_sub(1) as usize,
                )),
                count as usize,
            )
        }
    }

    pub unsafe fn add_use(this: *mut Self, graph: *const Graph, node: OpIndex, mut use_: OpIndex) {
        let input_offset = (*FixedOpIndexSidetable::<PerOperationUses>::index(&raw mut (*this).table, node)).offset;
        let input_count =
            &raw mut (*FixedOpIndexSidetable::<PerOperationUses>::index(&raw mut (*this).table, node)).count;
        if input_offset > 0 {
            *ZoneVector::<OpIndex>::index(
                &raw mut (*this).uses,
                (input_offset as u32).wrapping_add(*input_count) as usize,
            ) = use_;
        } else {
            let uses = ZoneVector::<ZoneVector<OpIndex>>::index(
                &raw mut (*this).saturated_uses,
                input_offset.wrapping_neg().wrapping_sub(1) as usize,
            );
            ZoneVector::<OpIndex>::emplace_back(uses, &raw mut use_);
        }
        *input_count = (*input_count).wrapping_add(1);
    }
}
