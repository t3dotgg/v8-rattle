// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-revec-reducer.cc, src/compiler/turboshaft/wasm-revec-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/wasm_revec_reducer.rs, or alone.

use super::*;

impl WasmRevecReducer {
    #[inline]
    pub unsafe fn reduce_input_graph_simd128_constant(
        this: *mut Self,
        ig_index: V<Simd128>,
        constant_op: *const Simd128ConstantOp,
    ) -> V<Simd128> {
        let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index.base);
        if pnode.is_null() {
            return V::from_op_index(UniformReducerAdapter::<
                EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
            >::reduce_input_graph_simd128_constant_op_index::<
                Self,
                Self,
                EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
                AssemblerOpInterfaceWasmRevecReducer,
                (),
                (),
                (),
                0,
                AssemblerOpInterfaceWasmRevecReducer,
            >(
                this as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>>,
                ig_index.base,
                constant_op,
            ));
        }
        let mut og_index = PackNode::revectorized_node(pnode);
        // Skip revectorized node.
        if !og_index.base.valid() {
            let inputs = *PackNode::nodes(pnode);
            let op0 = Operation::cast::<Simd128ConstantOp>(Graph::get(
                AssemblerWasmRevecReducer::input_graph(Self::asm(this)),
                inputs.index(0),
            ));
            let op1 = Operation::cast::<Simd128ConstantOp>(Graph::get(
                AssemblerWasmRevecReducer::input_graph(Self::asm(this)),
                inputs.index(1),
            ));
            rt::local!(value, [u8; SIMD256_SIZE as usize]);
            rt::memcpy_inline(
                value as *mut rt::c_void,
                array::<u8, 16>::data(&raw const (*op0).value) as *const rt::c_void,
                SIMD128_SIZE as usize,
            );
            rt::memcpy_inline(
                (value as *mut u8).offset(SIMD128_SIZE as isize) as *mut rt::c_void,
                array::<u8, 16>::data(&raw const (*op1).value) as *const rt::c_void,
                SIMD128_SIZE as usize,
            );
            og_index = AssemblerOpInterfaceWasmRevecReducer::simd256_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                value as *const u8,
            );
            PackNode::set_revectorized_node(pnode, og_index);
        }
        V::from_op_index(Self::get_extract_op_if_needed(this, pnode, ig_index.base, og_index.base))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_load_transform(
        this: *mut Self,
        ig_index: V<Simd128>,
        load_transform: *const Simd128LoadTransformOp,
    ) -> V<Simd128> {
        // If this load transform is the shared k64Zero input of one or more
        // matched Load8x8U shuffle patterns, emit the vector load-transform(s)
        // here, at the load transform's own position, so they can't be
        // reordered past a store that may follow before the shuffles are
        // reached. A single load transform can feed multiple distinct shuffle
        // patterns.
        let shuffle_pnodes = WasmRevecAnalyzer::get_load_shuffle_pack_nodes((*this).analyzer, ig_index.base);
        if !shuffle_pnodes.is_null() {
            for shuffle_pnode in rt::values(
                ZoneVector::<*mut ShufflePackNode>::begin_mut(shuffle_pnodes),
                ZoneVector::<*mut ShufflePackNode>::end_mut(shuffle_pnodes),
            ) {
                if PackNode::revectorized_node(shuffle_pnode as *const PackNode).base.valid() {
                    continue;
                }
                let mut base = GraphVisitor::<Self>::map_to_new_graph_v::<Word64, false, AssemblerWasmRevecReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Simd128LoadTransformOp::base(load_transform),
                    -1,
                );
                let index = GraphVisitor::<Self>::map_to_new_graph_v::<Word64, false, AssemblerWasmRevecReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Simd128LoadTransformOp::index(load_transform),
                    -1,
                );
                let shuffle_og_index = AssemblerOpInterfaceWasmRevecReducer::simd256_load_transform(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    base,
                    index,
                    (*load_transform).load_kind,
                    Simd256LoadTransformOpTransformKind::_8x8U,
                    (*load_transform).offset,
                );
                PackNode::set_revectorized_node(shuffle_pnode as *mut PackNode, shuffle_og_index);
            }
        }
        let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index.base);
        if pnode.is_null() || !PackNode::is_default_pack_node(pnode) {
            return V::from_op_index(UniformReducerAdapter::<
                EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
            >::reduce_input_graph_simd128_load_transform_op_index::<
                Self,
                Self,
                EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
                AssemblerOpInterfaceWasmRevecReducer,
                (),
                (),
                GraphEmitter<StackBottom<AssemblerWasmRevecReducer, List1GraphEmitter>>,
                (),
                (),
                0,
                AssemblerOpInterfaceWasmRevecReducer,
                AssemblerOpInterfaceWasmRevecReducer,
            >(
                this as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>>,
                ig_index.base,
                load_transform,
            ));
        }
        let mut og_index = PackNode::revectorized_node(pnode);
        // Skip revectorized node.
        if !og_index.base.valid() {
            let mut base = GraphVisitor::<Self>::map_to_new_graph_v::<Word64, false, AssemblerWasmRevecReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                Simd128LoadTransformOp::base(load_transform),
                -1,
            );
            let index = GraphVisitor::<Self>::map_to_new_graph_v::<Word64, false, AssemblerWasmRevecReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                Simd128LoadTransformOp::index(load_transform),
                -1,
            );
            let offset = (*load_transform).offset;
            if !is_splat(*PackNode::nodes(pnode)) && (*PackNode::nodes(pnode)).index(0).ne(ig_index.base) {
                // Needs to update offset and base to align with node0.
                let op0 = Operation::cast::<Simd128LoadTransformOp>(Graph::get(
                    AssemblerWasmRevecReducer::input_graph(Self::asm(this)),
                    (*PackNode::nodes(pnode)).index(0),
                ));
                let add_op0 = Operation::cast::<WordBinopOp>(Graph::get(
                    AssemblerWasmRevecReducer::input_graph(Self::asm(this)),
                    Simd128LoadTransformOp::base(op0).base,
                ));
                let offset0 = Operation::cast::<ConstantOp>(Graph::get(
                    AssemblerWasmRevecReducer::input_graph(Self::asm(this)),
                    WordBinopOp::right(add_op0).base,
                ));
                let add_op = Operation::cast_mut::<WordBinopOp>(Graph::get_mut(
                    AssemblerWasmRevecReducer::output_graph(Self::asm(this)),
                    base.base,
                )) as *const WordBinopOp;
                let offset1 = Operation::cast_mut::<ConstantOp>(Graph::get_mut(
                    AssemblerWasmRevecReducer::output_graph(Self::asm(this)),
                    WordBinopOp::right(add_op).base,
                )) as *const ConstantOp;
                if !ConstantOp::eq(offset0, offset1) {
                    let og_offset0 = AssemblerOpInterfaceWasmRevecReducer::word_ptr_constant::<(), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstantOp::word64(offset0),
                    );
                    base = V::<Word64>::cast::<Word>(AssemblerOpInterfaceWasmRevecReducer::word_binop(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        WordBinopOp::left(add_op),
                        V::<Word>::from_v::<Word64>(og_offset0),
                        WordBinopOpKind::Add,
                        WordRepresentation::word64(),
                    ));
                }
            }
            og_index = AssemblerOpInterfaceWasmRevecReducer::simd256_load_transform(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                base,
                index,
                (*load_transform).load_kind,
                Self::get256_load_transform_kind_from128((*load_transform).transform_kind),
                offset,
            );
            PackNode::set_revectorized_node(pnode, og_index);
        }
        V::from_op_index(Self::get_extract_op_if_needed(this, pnode, ig_index.base, og_index.base))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load(this: *mut Self, ig_index: OpIndex, load: *const LoadOp) -> OpIndex {
        // If this load is the shared input of one or more matched shuffle-splat
        // patterns (k32Splat/k64Splat), emit the vector load-transform(s) here,
        // at the load's own position, so they can't be reordered past a store
        // that may follow before the shuffle(s) are reached. A single load can
        // feed multiple distinct splat patterns (e.g. splatting two different
        // lanes of the same 128-bit load). The scalar load below is still
        // emitted normally afterward, since it may have other, non-packed uses.
        let shuffle_pnodes = WasmRevecAnalyzer::get_load_shuffle_pack_nodes((*this).analyzer, ig_index);
        if !shuffle_pnodes.is_null() {
            for shuffle_pnode in rt::values(
                ZoneVector::<*mut ShufflePackNode>::begin_mut(shuffle_pnodes),
                ZoneVector::<*mut ShufflePackNode>::end_mut(shuffle_pnodes),
            ) {
                if PackNode::revectorized_node(shuffle_pnode as *const PackNode).base.valid() {
                    continue;
                }
                let is_32 = matches!(
                    SpecificInfo::kind(ShufflePackNode::info(shuffle_pnode)),
                    SpecificInfoKind::S256Load32Transform
                );
                let bytes_per_lane: i32 = if is_32 { 4 } else { 8 };
                // Mask splat_index to get the lane offset within the 128-bit vector.
                // For 32-bit lanes: mask is 3 (bits 0-1), for 64-bit lanes: mask is 1
                // (bit 0).
                let lane_mask: i32 = if is_32 { 3 } else { 1 };
                // splat_index*bytes_per_lane is at most 12 (for 32-bit) or 8 (for
                // 64-bit); load.offset is the WASM memarg immediate (up to
                // INT32_MAX). Compute in int64 to avoid signed-int32 overflow that
                // would sign-extend to a negative base.
                let splat_offset =
                    (((*ShufflePackNode::info(shuffle_pnode)).splat_index() & lane_mask) * bytes_per_lane) as isize;
                let offset = splat_offset + (*load).offset as isize;
                let base = AssemblerOpInterfaceWasmRevecReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(
                        GraphVisitor::<Self>::map_to_new_graph_op_index_op_index::<AssemblerWasmRevecReducer>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            LoadOp::base(load),
                            -1,
                        ),
                    ),
                    ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmRevecReducer::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        offset,
                    )),
                );
                let index = V::<Word64>::from_op_index(if LoadOp::index(load).has_value() {
                    GraphVisitor::<Self>::map_to_new_graph_op_index_op_index::<AssemblerWasmRevecReducer>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        LoadOp::index(load).value(),
                        -1,
                    )
                } else {
                    AssemblerOpInterfaceWasmRevecReducer::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        0,
                    )
                    .base
                });
                let transform_kind: Simd256LoadTransformOpTransformKind = if is_32 {
                    Simd256LoadTransformOpTransformKind::_32Splat
                } else {
                    Simd256LoadTransformOpTransformKind::_64Splat
                };
                let shuffle_og_index = AssemblerOpInterfaceWasmRevecReducer::simd256_load_transform(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    base,
                    index,
                    (*load).kind,
                    transform_kind,
                    0,
                );
                PackNode::set_revectorized_node(shuffle_pnode as *mut PackNode, shuffle_og_index);
            }
        }
        let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index);
        if pnode.is_null() || !PackNode::is_default_pack_node(pnode) {
            return UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>>::reduce_input_graph_load_op_index_2::<Self, Self, EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>, AssemblerOpInterfaceWasmRevecReducer, 0, AssemblerOpInterfaceWasmRevecReducer, (), (), ()>(this as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>>, ig_index, load);
        }
        let mut og_index = PackNode::revectorized_node(pnode).base;
        // Skip revectorized node.
        if !og_index.valid() {
            let start = Operation::cast::<LoadOp>(WasmRevecAnalyzer::get_start_operation(
                (*this).analyzer,
                pnode,
                ig_index,
                &raw const (*load).base.base,
            ));
            let base = GraphVisitor::<Self>::map_to_new_graph_op_index_op_index::<AssemblerWasmRevecReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                LoadOp::base(load),
                -1,
            );
            // We need to use {load}'s index here because there could be different
            // ChangeOps from the same index. If {start} != {load}, it's possible
            // that the ChangeOp of {start} has not been visited yet.
            let index = GraphVisitor::<Self>::map_to_new_graph_optional_op_index::<AssemblerWasmRevecReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                LoadOp::index(load),
                -1,
            );
            og_index = AssemblerOpInterfaceWasmRevecReducer::load_optional_op_index_graph_visitor(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                base,
                index,
                (*load).kind,
                MemoryRepresentation::simd256(),
                (*start).offset,
                0,
            );
            PackNode::set_revectorized_node(pnode, V::<Simd256>::from_op_index(og_index));
        }
        // Emit extract op if needed.
        Self::get_extract_op_if_needed(this, pnode, ig_index, og_index)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_binop(
        this: *mut Self,
        ig_index: V<Simd128>,
        op: *const Simd128BinopOp,
    ) -> V<Simd128> {
        let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index.base);
        if pnode.is_null() || !PackNode::is_default_pack_node(pnode) {
            return V::from_op_index(UniformReducerAdapter::<
                EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
            >::reduce_input_graph_simd128_binop_2::<
                Self,
                Self,
                EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
                AssemblerOpInterfaceWasmRevecReducer,
                (),
                (),
                GraphEmitter<StackBottom<AssemblerWasmRevecReducer, List1GraphEmitter>>,
                (),
                (),
                0,
                AssemblerOpInterfaceWasmRevecReducer,
                AssemblerOpInterfaceWasmRevecReducer,
            >(
                this as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>>,
                ig_index.base,
                op,
            ));
        }
        let mut og_index = PackNode::revectorized_node(pnode);
        // Skip revectorized node.
        if !og_index.base.valid() {
            if PackNode::get_operands_size(pnode) < 2 {
                let left = GraphVisitor::<Self>::map_to_new_graph_v::<Simd128, false, AssemblerWasmRevecReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Simd128BinopOp::left(op),
                    -1,
                );
                let right = GraphVisitor::<Self>::map_to_new_graph_v::<Simd128, false, AssemblerWasmRevecReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Simd128BinopOp::right(op),
                    -1,
                );
                og_index = AssemblerOpInterfaceWasmRevecReducer::simd256_binop_simd128(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    left,
                    right,
                    Self::get_simd256_bin_op_kind((*op).kind),
                );
            } else {
                let left =
                    V::<Simd256>::from_op_index(WasmRevecAnalyzer::get_reduced_input((*this).analyzer, pnode, 0));
                let right =
                    V::<Simd256>::from_op_index(WasmRevecAnalyzer::get_reduced_input((*this).analyzer, pnode, 1));
                og_index = AssemblerOpInterfaceWasmRevecReducer::simd256_binop(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    left,
                    right,
                    Self::get_simd256_bin_op_kind((*op).kind),
                );
            }
            PackNode::set_revectorized_node(pnode, og_index);
        }
        V::from_op_index(Self::get_extract_op_if_needed(this, pnode, ig_index.base, og_index.base))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_shift(
        this: *mut Self,
        ig_index: V<Simd128>,
        op: *const Simd128ShiftOp,
    ) -> V<Simd128> {
        let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index.base);
        if pnode.is_null() {
            return V::from_op_index(UniformReducerAdapter::<
                EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
            >::reduce_input_graph_simd128_shift_op_index::<
                Self,
                Self,
                EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
                AssemblerOpInterfaceWasmRevecReducer,
                (),
                (),
                (),
                0,
                AssemblerOpInterfaceWasmRevecReducer,
            >(
                this as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>>,
                ig_index.base,
                op,
            ));
        }
        let mut og_index = PackNode::revectorized_node(pnode);
        // Skip revectorized node.
        if !og_index.base.valid() {
            let input = V::<Simd256>::from_op_index(WasmRevecAnalyzer::get_reduced_input((*this).analyzer, pnode, 0));
            let shift = GraphVisitor::<Self>::map_to_new_graph_v::<Word32, false, AssemblerWasmRevecReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                Simd128ShiftOp::shift(op),
                -1,
            );
            og_index = AssemblerOpInterfaceWasmRevecReducer::simd256_shift(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                input,
                shift,
                Self::get_simd256_shift_op_kind((*op).kind),
            );
            PackNode::set_revectorized_node(pnode, og_index);
        }
        V::from_op_index(Self::get_extract_op_if_needed(this, pnode, ig_index.base, og_index.base))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_splat(
        this: *mut Self,
        ig_index: V<Simd128>,
        op: *const Simd128SplatOp,
    ) -> V<Simd128> {
        let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index.base);
        if pnode.is_null() {
            return V::from_op_index(UniformReducerAdapter::<
                EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
            >::reduce_input_graph_simd128_splat_op_index::<
                Self,
                Self,
                EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
                AssemblerOpInterfaceWasmRevecReducer,
                (),
                (),
                (),
                0,
                AssemblerOpInterfaceWasmRevecReducer,
            >(
                this as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>>,
                ig_index.base,
                op,
            ));
        }
        let mut og_index = PackNode::revectorized_node(pnode);
        // Skip revectorized node.
        if !og_index.base.valid() {
            og_index = AssemblerOpInterfaceWasmRevecReducer::simd256_splat(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                GraphVisitor::<Self>::map_to_new_graph_v::<Any, false, AssemblerWasmRevecReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Simd128SplatOp::input(op),
                    -1,
                )
                .base,
                Self::get256_splat_op_kind_from128((*op).kind),
            );
            PackNode::set_revectorized_node(pnode, og_index);
        }
        V::from_op_index(Self::get_extract_op_if_needed(this, pnode, ig_index.base, og_index.base))
    }

    #[inline]
    pub unsafe fn reduce_force_or_intersect_pack_node<
        Op: Copy,
        Continuation: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        pnode: *mut PackNode,
        ig_index: OpIndex,
        og_index: *mut OpIndex,
    ) where
        Continuation: ReduceInputGraph<Op, T, U, T2_3, W, X, Y, Z, (), (), (), (), ()>
            + New<EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>>,
    {
        let mut og_inputs = array::<OpIndex, 2>::new();
        // The operation order in pnode is determined by the store or reduce
        // seed when building the SLPTree. It is not guaranteed to align with
        // the visiting order in each basic block from the input graph. E.g. we
        // can have a block including operations {a1, a2, b1, b2}, and the
        // SLPTree can be pnode1: (a2, a1), pnode2: (b1, b2) if a2 is input
        // of b1, and a1 is input of b2.
        let swap_order = (*PackNode::nodes(pnode)).index(0).gt((*PackNode::nodes(pnode)).index(1));
        let mut idx: usize = 0;
        while idx < (*PackNode::nodes(pnode)).size() {
            'next: {
                let i: usize = if swap_order { 1usize.wrapping_sub(idx) } else { idx };
                let cur_index = (*PackNode::nodes(pnode)).index(i);
                if (*og_index).valid() && cur_index.eq(ig_index) {
                    *array::<OpIndex, 2>::index_mut(&raw mut og_inputs, i) = *og_index;
                } else {
                    // The current index may already be reduced by the IntersectPackNode.
                    *array::<OpIndex, 2>::index_mut(&raw mut og_inputs, i) =
                        GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_can_be_invalid::<
                            AssemblerWasmRevecReducer,
                        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), cur_index, -1);
                }
                if (*array::<OpIndex, 2>::index_mut(&raw mut og_inputs, i)).valid() {
                    break 'next;
                }
                if cur_index.ne(ig_index) {
                    Self::reduce_inputs_of_op(this, ig_index, cur_index);
                }
                let op = Operation::cast::<Op>(Graph::get(
                    AssemblerWasmRevecReducer::input_graph(Self::asm(this)),
                    cur_index,
                ));
                *array::<OpIndex, 2>::index_mut(&raw mut og_inputs, i) = <Continuation as ReduceInputGraph<
                    Op,
                    T,
                    U,
                    T2_3,
                    W,
                    X,
                    Y,
                    Z,
                    (),
                    (),
                    (),
                    (),
                    (),
                >>::reduce_input_graph(
                    &mut <Continuation as New<EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>>>::new(
                        this as *mut EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
                    ),
                    cur_index,
                    op,
                );
                if cur_index.eq(ig_index) {
                    *og_index = *array::<OpIndex, 2>::index_mut(&raw mut og_inputs, i);
                } else {
                    // We have to create the mapping as cur_index may exist in other
                    // IntersectPackNode and reduce again.
                    GraphVisitor::<Self>::create_old_to_new_mapping::<AssemblerWasmRevecReducer>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        cur_index,
                        *array::<OpIndex, 2>::index_mut(&raw mut og_inputs, i),
                    );
                }
            }
            idx += 1;
        }
        let revec_index = AssemblerOpInterfaceWasmRevecReducer::simd_pack128_to256(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            index::V::<Simd128>::from_op_index(*array::<OpIndex, 2>::index_mut(&raw mut og_inputs, 0)),
            index::V::<Simd128>::from_op_index(*array::<OpIndex, 2>::index_mut(&raw mut og_inputs, 1)),
        )
        .base;
        PackNode::set_revectorized_node(pnode, index::V::<Simd256>::from_op_index(revec_index));
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation<
        Op: Copy,
        Continuation: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Op,
    ) -> OpIndex
    where
        Continuation: New<EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>>
            + ReduceInputGraph<Op, T, U, T2_3, W, X, Y, Z, (), (), (), (), ()>,
    {
        let mut og_index = OpIndex::new();
        // Reduce ForcePackNode.
        let p = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index);
        if !p.is_null() && PackNode::is_force_pack_node(p) {
            let pnode = PackNode::as_force_pack_node(p);
            if !PackNode::revectorized_node(pnode as *const PackNode).base.valid() {
                match ForcePackNode::force_pack_type(pnode) {
                    ForcePackType::Splat => {
                        // The og_index may already be reduced by an IntersectPackNode.
                        let mut reduced_index = GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_can_be_invalid::<
                            AssemblerWasmRevecReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ig_index, -1
                        );
                        if !reduced_index.valid() {
                            let mut t = <Continuation as New<
                                EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
                            >>::new(
                                this as *mut EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>
                            );
                            reduced_index = <Continuation as ReduceInputGraph<
                                Op,
                                T,
                                U,
                                T2_3,
                                W,
                                X,
                                Y,
                                Z,
                                (),
                                (),
                                (),
                                (),
                                (),
                            >>::reduce_input_graph(&raw mut t, ig_index, op);
                            og_index = reduced_index;
                        }
                        let revec_index = AssemblerOpInterfaceWasmRevecReducer::simd_pack128_to256(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            index::V::<Simd128>::from_op_index(reduced_index),
                            index::V::<Simd128>::from_op_index(reduced_index),
                        )
                        .base;
                        PackNode::set_revectorized_node(
                            pnode as *mut PackNode,
                            index::V::<Simd256>::from_op_index(revec_index),
                        );
                    }
                    ForcePackType::General => {
                        Self::reduce_force_or_intersect_pack_node::<
                            Op,
                            Continuation,
                            T,
                            U,
                            V,
                            W,
                            X,
                            Y,
                            Z,
                            T2,
                            T2_2,
                            T2_3,
                        >(this, pnode as *mut PackNode, ig_index, &raw mut og_index);
                    }
                }
            }
        }
        // Reduce IntersectPackNode.
        let intersect_packnodes = WasmRevecAnalyzer::get_intersect_pack_nodes((*this).analyzer, ig_index);
        if !intersect_packnodes.is_null() {
            for pnode in rt::values(
                ZoneVector::<*mut PackNode>::begin_mut(intersect_packnodes),
                ZoneVector::<*mut PackNode>::end_mut(intersect_packnodes),
            ) {
                if !PackNode::revectorized_node(pnode).base.valid() {
                    Self::reduce_force_or_intersect_pack_node::<Op, Continuation, T, U, V, W, X, Y, Z, T2, T2_2, T2_3>(
                        this,
                        pnode,
                        ig_index,
                        &raw mut og_index,
                    );
                }
            }
        }
        if og_index.valid() {
            return og_index;
        }
        if GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_can_be_invalid::<AssemblerWasmRevecReducer>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ig_index,
            -1,
        )
        .valid()
        {
            // The op is already emitted while emitting ForcePackNode input trees.
            return OpIndex::invalid();
        }
        <Continuation as ReduceInputGraph<Op, T, U, T2_3, W, X, Y, Z, (), (), (), (), ()>>::reduce_input_graph(
            &mut <Continuation as New<EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>>>::new(
                this as *mut EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
            ),
            ig_index,
            op,
        )
    }
}

impl<
    Op: Copy,
    Continuation: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
>
    ReduceInputGraphOperation<
        Op,
        Continuation,
        T,
        U,
        V,
        W,
        X,
        Y,
        Z,
        T2,
        T2_2,
        T2_3,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for WasmRevecReducer
where
    Continuation: New<EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>>
        + ReduceInputGraph<Op, T, U, T2_3, W, X, Y, Z, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, op: *const Op) -> OpIndex {
        WasmRevecReducer::reduce_input_graph_operation::<Op, Continuation, T, U, V, W, X, Y, Z, T2, T2_2, T2_3>(
            this, ig_index, op,
        )
    }
}
