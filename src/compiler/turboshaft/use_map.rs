// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/use-map.cc, src/compiler/turboshaft/use-map.h

use crate::include::v8_maybe::New;
use crate::lib::utility::pair;
use crate::src::base::vector::Vector;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, OpIndex, V};
use crate::src::compiler::turboshaft::operations::{FrameStateOp, MakeTupleOp, Operation, OperationT, PhiOp, ReturnOp};
use crate::src::compiler::turboshaft::representations::{MaybeRegisterRepresentation, RegisterRepresentation, eq};
use crate::src::compiler::turboshaft::sidetable::FixedOpIndexSidetable;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn construct(&self, graph: Ptr<Graph>, zone: Ptr<Zone>) {
        self.construct_with_filter(graph, zone, UseMapClosure { _empty: 0 }.to_fn());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UseMapClosure {
    pub _empty: u8,
}

impl UseMapClosure {
    #[inline]
    pub unsafe fn __invoke(graph: Ptr<Graph>, op: Ptr<Operation>, zone: Ptr<Zone>) -> bool {
        rt::zeroed!(Self).call(graph, op, zone)
    }

    pub unsafe fn __invoke_plain(p0: *const Graph, p1: *const Operation, p2: *mut Zone) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*const Graph, *const Operation, *mut Zone) -> bool> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(&self, graph: Ptr<Graph>, op: Ptr<Operation>, zone: Ptr<Zone>) -> bool { false }
}

rt::forward!(PerOperationUses as New: new() -> Self = Self::new);

/// Simd128UseMap computes uses of revectorizable Simd128 operations of the given
/// turboshaft graph and skips other operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Simd128UseMap {
    pub base: UseMap,
}

rt::derives!(Simd128UseMap, base: UseMap);

impl Simd128UseMap {
    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<Graph>, zone: Ptr<Zone>) {
        UseMap::construct_with_filter(self, graph, zone, Simd128UseMapClosure { _empty: 0 }.to_fn());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Simd128UseMapClosure {
    pub _empty: u8,
}

impl Simd128UseMapClosure {
    #[inline]
    pub unsafe fn __invoke(graph: Ptr<Graph>, op: Ptr<Operation>, zone: Ptr<Zone>) -> bool {
        rt::zeroed!(Self).call(graph, op, zone)
    }

    pub unsafe fn __invoke_plain(p0: *const Graph, p1: *const Operation, p2: *mut Zone) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*const Graph, *const Operation, *mut Zone) -> bool> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(&self, graph: Ptr<Graph>, op: Ptr<Operation>, zone: Ptr<Zone>) -> bool {
        let has_revectorizable_simd128_output = |op: Ptr<Operation>| -> bool {
            // Revectorizable Simd128 operations only have single output.
            op.outputs_rep().size() == 1 && eq(op.outputs_rep().index(0).base, RegisterRepresentation::simd128().base)
        };
        if has_revectorizable_simd128_output(op) {
            return false;
        }
        // Identify input_reps of ReturnOp and FrameStateOp (which don't
        // track inputs_rep, except for the Word32 popcount input of
        // ReturnOp).
        if !op.try_cast::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>().is_null()
            || !op.try_cast::<FrameStateOp, { OperationT::<FrameStateOp>::OPCODE as u8 }>().is_null()
        {
            let range = op.inputs();
            for input in rt::values(range.begin(), range.end()) {
                let input_op = graph.get(input);
                if has_revectorizable_simd128_output(input_op) {
                    return false;
                }
            }
            return true;
        }
        let mut storage = ZoneVector::<MaybeRegisterRepresentation>::new(zone);
        let range = op.inputs_rep(storage.p());
        for rep in rt::values(range.begin(), range.end()) {
            if eq(rep, MaybeRegisterRepresentation::simd128()) {
                return false;
            }
        }
        true
    }
}

impl UseMap {
    pub unsafe fn construct_with_filter(
        &self,
        graph: Ptr<Graph>,
        mut zone: Ptr<Zone>,
        filter: Option<unsafe fn(*const Graph, *const Operation, *mut Zone) -> bool>,
    ) {
        self.m().table = FixedOpIndexSidetable::<PerOperationUses>::new(graph.op_id_count() as usize, zone, graph);
        self.m().uses = ZoneVector::<OpIndex>::new(zone);
        self.m().saturated_uses = ZoneVector::<ZoneVector<OpIndex>>::new(zone);
        let delayed_phi_uses = ZoneVector::<pair<OpIndex, OpIndex>>::new(zone);
        // We preallocate for 2 uses per operation.
        self.uses.reserve(graph.op_id_count().wrapping_mul(2) as usize);
        // We skip {offset:0} to use {offset == 0} as uninitialized.
        let mut offset: u32 = 1;
        let mut index: u32 = 0;
        while index < graph.block_count() {
            let block_index = BlockIndex::with_id(index);
            let block = graph.get_block_index(block_index);
            let block_ops = graph.operation_indices(block);
            let begin = block_ops.begin();
            let end = block_ops.end();
            while begin.ne(end) {
                'next: {
                    let mut op_index = begin.deref();
                    let op = graph.get(op_index);
                    // MakeTupleOp is a synthetic meta-operation that cannot have uses and is
                    // excluded from saturated_use_count (see Graph::increment_input_uses). Skip
                    // it completely so UseMap neither allocates table entries for it nor
                    // records its inputs as used.
                    if op.is::<{ OperationT::<MakeTupleOp>::OPCODE as u8 }>() {
                        break 'next;
                    }
                    // When we see a definition, we allocate space in the {uses}.
                    // DCHECK_EQ(table[op_index].offset, 0);
                    // DCHECK_EQ(table[op_index].count, 0);
                    if op.saturated_use_count.is_saturated() {
                        self.table.index_mut(op_index).m().offset =
                            (self.saturated_uses.size() as i32).wrapping_neg().wrapping_sub(1);
                        self.saturated_uses.emplace_back_ref(zone.p());
                        self.saturated_uses.back_mut().reserve(u8::MAX as usize);
                    } else {
                        self.table.index_mut(op_index).m().offset = offset as i32;
                        offset = offset.wrapping_add(op.saturated_use_count.get_unsaturated() as u32);
                        self.uses.resize(offset as usize);
                    }
                    if rt::known(filter)(graph.raw(), op.raw(), zone.raw()) {
                        break 'next;
                    }
                    if block.is_loop() {
                        let phi = op.try_cast::<PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>();
                        if !phi.is_null() {
                            // DCHECK_EQ(phi->input_count, PhiOp::kLoopPhiInputCount);
                            self.add_use(graph, phi.forward_edge().base, op_index);
                            // Delay back edge of loop Phis.
                            delayed_phi_uses.emplace_back_3::<V<Any>, Ptr<OpIndex>, _, _>(
                                Ptr::to(&mut phi.back_edge()),
                                op_index.p(),
                            );
                            break 'next;
                        }
                    }
                    // Add uses.
                    let range = op.inputs();
                    for input_index in rt::values(range.begin(), range.end()) {
                        self.add_use(graph, input_index, op_index);
                    }
                }
                begin.inc();
            }
            index += 1;
        }
        for at_3 in rt::each(delayed_phi_uses.begin_mut(), delayed_phi_uses.end_mut()) {
            let pair { first: input_index, second: mut op_index } = *at_3;
            self.add_use(graph, input_index, op_index);
        }
    }

    pub unsafe fn uses(&self, index: OpIndex) -> Vector<OpIndex> {
        rt::dcheck!(index.valid());
        let offset = self.table.index(index).offset;
        let count = self.table.index(index).count;
        rt::dcheck!(offset != 0);
        if offset > 0 {
            Vector::with_data(self.uses.data().offset(offset as isize), count as usize)
        } else {
            Vector::with_data(
                self.saturated_uses.index(offset.wrapping_neg().wrapping_sub(1) as usize).data(),
                count as usize,
            )
        }
    }

    pub unsafe fn add_use(&self, graph: Ptr<Graph>, node: OpIndex, mut use_: OpIndex) {
        let input_offset = self.table.index_mut(node).offset;
        let input_count = self.table.index_mut(node).count.p();
        rt::dcheck!(input_offset != 0);
        if input_offset > 0 {
            rt::dcheck!(*input_count < graph.get(node).saturated_use_count.get_maybe_saturated() as u32);
            // DCHECK(!uses[input_offset + input_count].valid());
            *self.uses.index_mut((input_offset as u32).wrapping_add(*input_count) as usize).m() = use_;
        } else {
            let uses = self.saturated_uses.index_mut(input_offset.wrapping_neg().wrapping_sub(1) as usize);
            // DCHECK_EQ(uses.size(), input_count);
            uses.emplace_back(use_.p());
        }
        *input_count.m() = (*input_count).wrapping_add(1);
    }
}
