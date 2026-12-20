// Copyright 2023 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/turboshaft-graph-interface-inl.h, src/wasm/turboshaft-graph-interface.cc, src/wasm/turboshaft-graph-interface.h
// What libv8.so has in another form than src/wasm/turboshaft_graph_interface.rs, or alone.

use super::*;
use crate::src::base::logging::unreachable;
use crate::test_::cctest::test_api;

impl<Assembler: Copy> WasmGraphBuilderBase<Assembler> {
    #[inline]
    pub unsafe fn load_internal_function_from_func_ref<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        this: *mut Self,
        func_ref: index::V<WasmFuncRef>,
        load_kind: LoadOpKind,
    ) -> index::V<WasmInternalFunction>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, T>>>>:
            ExternalConstant<U, T2, Z, W> + Load,
        Assembler: GeneratingUnreachableOperations,
        EmitProjectionReducer<V>: ReduceOperationWith5ArgsOpIndexLoadOpKind<
                index::V<HeapObject>,
                index::V<Word64>,
                ReduceLoadTrustedPointerContinuation<V>,
                W,
                X,
                Y,
                Z,
                (),
                (),
            >,
    {
        index::V::<WasmInternalFunction>::cast::<Object>(AssemblerOpInterface::<
            ReducerBase<GraphEmitter<StackBottom<Assembler, T>>>,
        >::load_trusted_pointer::<
            U,
            V,
            EmitProjectionReducer<V>,
            W,
            X,
            Y,
            Z,
            T2,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            index::V::<HeapObject>::from_v::<WasmFuncRef>(func_ref),
            load_kind,
            CppHeapPointerTagRange::new(WASM_INTERNAL_FUNCTION_TRUSTED_POINTER_TAG),
            offset_of!(WasmFuncRef, trusted_internal) as i32,
        ))
    }
}

impl TurboshaftGraphBuildingInterface {
    #[inline]
    pub unsafe fn loop_(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        block: *mut Control,
    ) {
        let loop_ = AssemblerDataViewLoweringReducerVariableReducer::new_loop_header(WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerVariableReducer,
        >::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
        ));
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            loop_,
        );
        AssemblerDataViewLoweringReducerVariableReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            ),
            loop_,
        );
        let mut can_be_innermost = false; // unused
        let assigned = WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::analyze_loop_assignment::<
            { NoValidationTag::VALIDATE },
        >(
            decoder as *mut WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>,
            Decoder::pc(decoder as *const Decoder),
            WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::num_locals(
                decoder as *const WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>,
            ),
            WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::zone(
                decoder as *const WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>,
            ),
            &raw mut can_be_innermost,
        );
        (*block).assigned = assigned;
        let mut i: u32 = 0;
        while i < WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::num_locals(
            decoder as *const WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>,
        ) {
            'next: {
                if !BitVector::contains(assigned, i as i32) {
                    break 'next;
                }
                let phi = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::pending_loop_phi_op_index::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    (*ZoneVector::<V<Any>>::index_mut(&raw mut (*this).ssa_env, i as usize)).base,
                    WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::representation_for(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::local_type(
                            decoder as *const WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            i,
                        )
                        .base,
                    ),
                );
                *ZoneVector::<V<Any>>::index_mut(&raw mut (*this).ssa_env, i as usize) = V::<Any>::from_op_index(phi);
            }
            i += 1;
        }
        let arity = (*block).base.start_merge.arity;
        let stack_base: *mut Value = if arity > 0 {
            WasmFullDecoderTurboshaftGraphBuildingInterface::stack_value(decoder, arity)
        } else {
            std::ptr::null_mut::<Value>()
        };
        for i in 0..arity {
            let phi = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::pending_loop_phi_op_index::<
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                (*stack_base.offset(i as isize)).op.base,
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::representation_for(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    (*stack_base.offset(i as isize)).base.type_.base,
                ),
            );
            (*<Merge<Value>>::index(&raw mut (*block).base.start_merge, i)).op = V::<Any>::from_op_index(phi);
        }
        Self::stack_check(this, JSStackCheckOpKind::Loop);
        let loop_merge = Self::new_block_with_phis(this, decoder, &raw mut (*block).base.start_merge);
        (*block).merge_block = loop_merge;
        (*block).false_or_loop_or_catch_block = loop_;
        if V8_FLAGS.wasm_code_coverage.to_bool() {
            Self::emit_coverage_instrumentation_if_reachable(this, decoder, EXPR_LOOP);
        }
    }

    #[inline]
    pub unsafe fn else_(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        if_block: *mut Control,
    ) {
        if ControlBase::<Value>::reachable(if_block as *const ControlBase<Value>) {
            Self::setup_control_flow_edge(
                this,
                decoder,
                (*if_block).merge_block,
                0,
                V::<Object>::from_op_index(OpIndex::invalid()),
                std::ptr::null_mut::<Merge<Value>>(),
            );
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                (*if_block).merge_block,
            );
        }
        Self::bind_block_and_generate_phis(
            this,
            decoder,
            (*if_block).false_or_loop_or_catch_block,
            std::ptr::null_mut::<Merge<Value>>(),
            std::ptr::null_mut::<OpIndex>(),
        );
    }

    #[inline]
    pub unsafe fn br_or_ret(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        depth: u32,
        drop_values: u32,
    ) {
        if depth == WasmFullDecoderTurboshaftGraphBuildingInterface::control_depth(decoder).wrapping_sub(1) {
            Self::do_return(this, decoder, drop_values);
        } else {
            let target = WasmFullDecoderTurboshaftGraphBuildingInterface::control_at(decoder, depth);
            Self::setup_control_flow_edge(
                this,
                decoder,
                (*target).merge_block,
                drop_values,
                V::<Object>::from_op_index(OpIndex::invalid()),
                std::ptr::null_mut::<Merge<Value>>(),
            );
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                (*target).merge_block,
            );
        }
    }

    #[inline]
    pub unsafe fn fall_thru_to(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        block: *mut Control,
    ) {
        // TODO(14108): Why is {block->reachable()} not reliable here? Maybe it is
        // not in other spots as well.
        if !AssemblerDataViewLoweringReducerVariableReducer::current_block(WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerVariableReducer,
        >::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
        ))
        .is_null()
        {
            Self::setup_control_flow_edge(
                this,
                decoder,
                (*block).merge_block,
                0,
                V::<Object>::from_op_index(OpIndex::invalid()),
                std::ptr::null_mut::<Merge<Value>>(),
            );
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                (*block).merge_block,
            );
        }
    }

    #[inline]
    pub unsafe fn pop_control(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        block: *mut Control,
    ) {
        match (*block).base.kind {
            ControlKind::ControlIf => {
                if ControlBase::<Value>::reachable(block as *const ControlBase<Value>) {
                    Self::setup_control_flow_edge(
                        this,
                        decoder,
                        (*block).merge_block,
                        0,
                        V::<Object>::from_op_index(OpIndex::invalid()),
                        std::ptr::null_mut::<Merge<Value>>(),
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        (*block).merge_block,
                    );
                }
                Self::bind_block_and_generate_phis(
                    this,
                    decoder,
                    (*block).false_or_loop_or_catch_block,
                    std::ptr::null_mut::<Merge<Value>>(),
                    std::ptr::null_mut::<OpIndex>(),
                );
                // Exceptionally for one-armed if, we cannot take the values from the
                // stack; we have to pass the stack values at the beginning of the
                // if-block.
                Self::setup_control_flow_edge(
                    this,
                    decoder,
                    (*block).merge_block,
                    0,
                    V::<Object>::from_op_index(OpIndex::invalid()),
                    &raw mut (*block).base.start_merge,
                );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    (*block).merge_block,
                );
                Self::bind_block_and_generate_phis(
                    this,
                    decoder,
                    (*block).merge_block,
                    ControlBase::<Value>::br_merge(block as *mut ControlBase<Value>),
                    std::ptr::null_mut::<OpIndex>(),
                );
            }
            ControlKind::ControlIfElse
            | ControlKind::ControlBlock
            | ControlKind::ControlTry
            | ControlKind::ControlTryCatch
            | ControlKind::ControlTryCatchAll => {
                // {block->reachable()} is not reliable here for exceptions, because
                // the decoder sets the reachability to the upper block's reachability
                // before calling this interface function.
                if !AssemblerDataViewLoweringReducerVariableReducer::current_block(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                ))
                .is_null()
                {
                    Self::setup_control_flow_edge(
                        this,
                        decoder,
                        (*block).merge_block,
                        0,
                        V::<Object>::from_op_index(OpIndex::invalid()),
                        std::ptr::null_mut::<Merge<Value>>(),
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        (*block).merge_block,
                    );
                }
                Self::bind_block_and_generate_phis(
                    this,
                    decoder,
                    (*block).merge_block,
                    ControlBase::<Value>::br_merge(block as *mut ControlBase<Value>),
                    std::ptr::null_mut::<OpIndex>(),
                );
            }
            ControlKind::ControlTryTable => {
                Self::bind_block_and_generate_phis(
                    this,
                    decoder,
                    (*block).merge_block,
                    ControlBase::<Value>::br_merge(block as *mut ControlBase<Value>),
                    std::ptr::null_mut::<OpIndex>(),
                );
            }
            ControlKind::ControlLoop => {
                let post_loop = Self::new_block_with_phis(this, decoder, std::ptr::null_mut::<Merge<Value>>());
                if ControlBase::<Value>::reachable(block as *const ControlBase<Value>) {
                    Self::setup_control_flow_edge(
                        this,
                        decoder,
                        post_loop,
                        0,
                        V::<Object>::from_op_index(OpIndex::invalid()),
                        std::ptr::null_mut::<Merge<Value>>(),
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        post_loop,
                    );
                }
                if !Block::is_bound((*block).false_or_loop_or_catch_block) {
                    // The loop is unreachable. In this case, no operations have been
                    // emitted for it. Do nothing.
                } else if Block::predecessor_count((*block).merge_block) == 0 {
                    // Turns out, the loop has no backedges, i.e. it is not quite a loop
                    // at all. Replace it with a merge, and its PendingPhis with one-input
                    // phis.
                    Block::set_kind((*block).false_or_loop_or_catch_block, BlockKind::Merge);
                    let range = Graph::operations_mut(
                        AssemblerDataViewLoweringReducerVariableReducer::output_graph(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        (*block).false_or_loop_or_catch_block,
                    );
                    let mut begin = iterator_range::<OperationIterator<*mut Graph>>::begin_2(&raw const range);
                    let end = iterator_range::<OperationIterator<*mut Graph>>::end_2(&raw const range);
                    while begin.ne(end) {
                        let op = OperationIterator::<*mut Graph>::deref(&raw mut begin);
                        let pending_phi = Operation::try_cast_mut::<
                            PendingLoopPhiOp,
                            { OperationT::<PendingLoopPhiOp>::OPCODE as u8 },
                        >(op);
                        if pending_phi.is_null() {
                            break;
                        }
                        let replaced = Graph::index(
                            AssemblerDataViewLoweringReducerVariableReducer::output_graph(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            op,
                        );
                        Graph::replace::<RegisterRepresentation>(
                            AssemblerDataViewLoweringReducerVariableReducer::output_graph(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            replaced,
                            vector_of_initializer_list::<OpIndex>(initializer_list::of(&[PendingLoopPhiOp::first(
                                pending_phi,
                            )])),
                            (*pending_phi).rep,
                        );
                        OperationIterator::<*mut Graph>::inc(&raw mut begin);
                    }
                } else {
                    // We abuse the start merge of the loop, which is not used otherwise
                    // anymore, to store backedge inputs for the pending phi stack values
                    // of the loop.
                    Self::bind_block_and_generate_phis(
                        this,
                        decoder,
                        (*block).merge_block,
                        ControlBase::<Value>::br_merge(block as *mut ControlBase<Value>),
                        std::ptr::null_mut::<OpIndex>(),
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        (*block).false_or_loop_or_catch_block,
                    );
                    let operations = Graph::operations_mut(
                        AssemblerDataViewLoweringReducerVariableReducer::output_graph(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        (*block).false_or_loop_or_catch_block,
                    );
                    let mut to = iterator_range::<OperationIterator<*mut Graph>>::begin_2(&raw const operations);
                    // The VariableReducer can introduce loop phis as well which are at
                    // the beginning of the block. We need to skip them.
                    while to.ne(iterator_range::<OperationIterator<*mut Graph>>::end_2(&raw const operations))
                        && Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(
                            OperationIterator::<*mut Graph>::arrow(&raw mut to),
                        )
                    {
                        OperationIterator::<*mut Graph>::inc(&raw mut to);
                    }
                    let mut it = BitVector::begin((*block).assigned);
                    while !IteratorBase::eq(&raw const it.base, &BitVector::end((*block).assigned).base) {
                        // The last bit represents the instance cache.
                        if IteratorBase::deref(&raw const it.base)
                            == ZoneVector::<V<Any>>::size(&raw const (*this).ssa_env) as i32
                        {
                            break;
                        }
                        let pending_phi = Operation::cast_mut::<PendingLoopPhiOp>(
                            OperationIterator::<*mut Graph>::arrow(&raw mut to),
                        );
                        let replaced = Graph::index(
                            AssemblerDataViewLoweringReducerVariableReducer::output_graph(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            OperationIterator::<*mut Graph>::deref(&raw mut to),
                        );
                        Graph::replace::<RegisterRepresentation>(
                            AssemblerDataViewLoweringReducerVariableReducer::output_graph(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            replaced,
                            vector_of_initializer_list::<OpIndex>(initializer_list::of(&[
                                PendingLoopPhiOp::first(pending_phi),
                                (*ZoneVector::<V<Any>>::index_mut(
                                    &raw mut (*this).ssa_env,
                                    IteratorBase::deref(&raw const it.base) as usize,
                                ))
                                .base,
                            ])),
                            (*pending_phi).rep,
                        );
                        BitVectorIterator::inc(&raw mut it);
                        OperationIterator::<*mut Graph>::inc(&raw mut to);
                    }
                    let mut i: u32 = 0;
                    while i < (*ControlBase::<Value>::br_merge(block as *mut ControlBase<Value>)).arity {
                        let pending_phi = Operation::cast_mut::<PendingLoopPhiOp>(
                            OperationIterator::<*mut Graph>::arrow(&raw mut to),
                        );
                        let replaced = Graph::index(
                            AssemblerDataViewLoweringReducerVariableReducer::output_graph(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            OperationIterator::<*mut Graph>::deref(&raw mut to),
                        );
                        Graph::replace::<RegisterRepresentation>(
                            AssemblerDataViewLoweringReducerVariableReducer::output_graph(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            replaced,
                            vector_of_initializer_list::<OpIndex>(initializer_list::of(&[
                                PendingLoopPhiOp::first(pending_phi),
                                (*<Merge<Value>>::index(
                                    ControlBase::<Value>::br_merge(block as *mut ControlBase<Value>),
                                    i,
                                ))
                                .op
                                .base,
                            ])),
                            (*pending_phi).rep,
                        );
                        i += 1;
                        OperationIterator::<*mut Graph>::inc(&raw mut to);
                    }
                }
                Self::bind_block_and_generate_phis(
                    this,
                    decoder,
                    post_loop,
                    std::ptr::null_mut::<Merge<Value>>(),
                    std::ptr::null_mut::<OpIndex>(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn do_return(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        drop_values: u32,
    ) {
        let return_count = FunctionSig::return_count((*decoder).base.sig);
        rt::local!(SmallZoneVector<OpIndex, 16>, return_values = SmallZoneVector::<OpIndex, 16>::construct_with_size::<{ INLINE_SIZE_16 }>(return_count, (*decoder).base.zone));
        let stack_base: *mut Value = if return_count == 0 {
            std::ptr::null_mut::<Value>()
        } else {
            WasmFullDecoderTurboshaftGraphBuildingInterface::stack_value(
                decoder,
                (return_count as u32).wrapping_add(drop_values),
            )
        };
        for i in 0..return_count {
            *SmallVectorZoneAllocator::<OpIndex, 16>::index_mut(
                return_values as *mut SmallVectorZoneAllocator<OpIndex, 16>,
                i,
            ) = (*stack_base.add(i)).op.base;
        }
        if V8_FLAGS.trace_wasm.to_bool() {
            let mut info = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int_ptr_constant(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                0,
            );
            if return_count == 1 {
                let return_type = FunctionSig::get_return((*decoder).base.sig, 0);
                let size = return_type.base.value_kind_size() as i32;
                // TODO(14108): This won't fit everything.
                info = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::stack_slot::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    size,
                    size,
                    false,
                );
                // TODO(14108): Write barrier might be needed.
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::store::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    info.base,
                    *SmallVectorZoneAllocator::<OpIndex, 16>::index_mut(
                        return_values as *mut SmallVectorZoneAllocator<OpIndex, 16>,
                        0,
                    ),
                    LoadOpKind::raw_aligned(),
                    MemoryRepresentation::from_machine_type(return_type.base.machine_type()),
                    WriteBarrierKind::NoWriteBarrier,
                    0,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
            }
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::wasm_call_runtime::<
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::zone(
                    decoder as *const WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>,
                ),
                FunctionId::WasmTraceExit,
                initializer_list::of(&[info.base]),
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::no_context_constant(rt::base_after::<
                    AssemblerData,
                    _,
                    _,
                >(
                    WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    ),
                )),
                CanThrow::new(true),
            );
        }
        if matches!(
            (*this).mode,
            TurboshaftGraphBuildingInterfaceMode::Regular | TurboshaftGraphBuildingInterfaceMode::InlinedTailCall
        ) {
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::return_word32_2::<
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    0,
                ),
                vector_of_small_zone_vector::<OpIndex, 16>(return_values).to_op_index_vector(),
            );
        } else {
            // Do not add return values if we are in unreachable code.
            if AssemblerDataViewLoweringReducerVariableReducer::generating_unreachable_operations(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                ),
            ) {
                return;
            }
            for i in 0..return_count {
                BlockPhis::add_input_for_phi(
                    (*this).return_phis,
                    i,
                    *SmallVectorZoneAllocator::<OpIndex, 16>::index_mut(
                        return_values as *mut SmallVectorZoneAllocator<OpIndex, 16>,
                        i,
                    ),
                );
            }
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                (*this).return_block,
            );
        }
    }

    #[inline]
    pub unsafe fn assert_null_typecheck(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        obj: *const Value,
        result: *mut Value,
    ) {
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_null(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                (*obj).get::<Object>(),
                (*obj).base.type_,
            )),
            trap_id::TRAP_ILLEGAL_CAST,
        );
        Self::forward(this, decoder, *obj, result);
    }

    #[inline]
    pub unsafe fn select(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        cond: Value,
        fval: Value,
        tval: Value,
        result: *mut Value,
    ) {
        (*result).op =
            V::<Any>::from_v::<Word32>(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::select::<
                Word32,
                Word32,
                SelectLoweringReducer<
                    DataViewLoweringReducer<
                        VariableReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >,
                    >,
                >,
                (),
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConstOrV::<Word32, u32>::from_v(cond.get::<Word32>()),
                tval.get::<Word32>(),
                fval.get::<Word32>(),
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::representation_for(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    tval.base.type_.base,
                ),
                BranchHint::None,
                SelectOpImplementation::Any,
            ));
    }

    #[inline]
    pub unsafe fn memory_grow(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        imm: *const MemoryIndexImmediate,
        value: *const Value,
        result: *mut Value,
    ) {
        if !WasmMemory::is_memory64((*imm).memory) {
            (*result).op = V::<Any>::from_v::<Word32>(Self::call_builtin_through_jumptable_wasm_memory_grow(
                this,
                decoder,
                initializer_list::of(&[
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        (*imm).base.index,
                    )
                    .base,
                    (*value).get::<Word32>().base,
                ]),
                CheckForException::No,
            ));
        } else {
            rt::object!(
                Label<LabelBase<false, Word64>>,
                done = Label::<LabelBase<false, Word64>>::construct_assembler::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                    SelectLoweringReducer<
                        DataViewLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >,
                        >,
                    >,
                >(
                    (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                )
            );
            {
                let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            &raw mut state,
                        );
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint64_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word64, usize>::from_v((*value).get::<Word64>()), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_constant_isize::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), MAX_INT as isize))), BranchHint::True), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        goto_4!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_int64(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_v(Self::call_builtin_through_jumptable_wasm_memory_grow(this, decoder, initializer_list::of(&[AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), (*imm).base.index).base, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word64, usize>::from_v((*value).get::<Word64>())).base]), CheckForException::No))));
                    } else if iteration == 1 && {
                        bound =
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                    {
                        goto_4!(
                            this,
                            done,
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_constant_isize::<
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>
                                )),
                                -1
                            )
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
            let result_64 = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                LabelBase<false, Word64>,
                TupleBoolV<V<Word64>>,
                List1ReducerBase,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
            (*result).op = V::<Any>::from_v::<Word64>(result_64);
        }
    }

    #[inline]
    pub unsafe fn get_string_index_of(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        string: V<String>,
        search: V<String>,
        mut start: V<Word32>,
    ) -> V<Word32> {
        // Clamp the start index.
        rt::object!(
            Label<LabelBase<false, Word32>>,
            clamped_start_label =
                Label::<LabelBase<false, Word32>>::construct_assembler::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                    SelectLoweringReducer<
                        DataViewLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >,
                        >,
                    >,
                >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto_if::<
            LabelBase<false, Word32>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(start),
                    ConstOrV::<Word32, u32>::new(0),
                ),
                BranchHint::None,
            ),
            clamped_start_label,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    0,
                ),
            ),
        );
        let length =
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_field::<Word32, (), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                V::<Object>::from_v::<String>(string),
                &AccessBuilder::for_string_length(),
            );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto_if::<
            LabelBase<false, Word32>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(start),
                    ConstOrV::<Word32, u32>::from_v(length),
                ),
                BranchHint::None,
            ),
            clamped_start_label,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(start),
        );
        goto_3!(this, clamped_start_label, length);
        let clamped_start = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
            List1ReducerBase,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            clamped_start_label,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        start = clamped_start;
        // This can't overflow because we've clamped `start` above.
        let start_smi = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tag_smi::<(), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(start),
        );
        let result_value = Self::call_builtin_through_jumptable_wasm_string_index_of(
            this,
            decoder,
            initializer_list::of(&[string.base, search.base, start_smi.base]),
            CheckForException::No,
        );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::untag_smi_smi_2::<(), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            result_value,
        )
    }

    /// Converts a Smi or HeapNumber to an intptr. The input is not validated.
    #[inline]
    pub unsafe fn change_tagged_number_to_int_ptr(this: *mut Self, tagged: V<Object>) -> V<Word64> {
        rt::object!(
            Label<LabelBase_2<false>>,
            smi_label =
                Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                    SelectLoweringReducer<
                        DataViewLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >,
                        >,
                    >,
                >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            heapnumber_label =
                Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                    SelectLoweringReducer<
                        DataViewLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >,
                        >,
                    >,
                >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase<false, Word64>>,
            done_label =
                Label::<LabelBase<false, Word64>>::construct_assembler::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                    SelectLoweringReducer<
                        DataViewLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >,
                        >,
                    >,
                >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        goto_if_3!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>
                    )),
                    tagged
                ),
                BranchHint::True
            ),
            smi_label
        );
        goto!(this, heapnumber_label);
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            smi_label,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let smi_length = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_int_ptr(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::untag_smi_smi_2::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    V::<Smi>::cast::<Object>(tagged),
                ),
            ),
        );
        goto_4!(this, done_label, smi_length);
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            heapnumber_label,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let float_value =
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_field::<Float64, (), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                tagged,
                &AccessBuilder::for_heap_number_value(),
            );
        goto_4!(this, done_label, V::<Word64>::cast_if_needed::<Word64>(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_float64_to_int64_overflow_undefined::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float64, f64>::from_v(float_value))));
        let length = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase<false, Word64>,
            TupleBoolV<V<Word64>>,
            List1ReducerBase,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            done_label,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        length
    }

    /// An `ArrayBuffer` can be resizable, i.e. it can shrink or grow.
    /// A `SharedArrayBuffer` can be growable, i.e. it can only grow. A `DataView`
    /// can be length-tracking or non-legth-tracking . A length-tracking `DataView`
    /// is tracking the length of the underlying buffer, i.e. it doesn't have a
    /// `byteLength` specified, which means that the length of the `DataView` is
    /// the length (or remaining length if `byteOffset != 0`) of the underlying
    /// array buffer. On the other hand, a non-length-tracking `DataView` has a
    /// `byteLength`.
    /// Depending on whether the buffer is resizable or growable and the `DataView`
    /// is length-tracking or non-length-tracking, getting the byte length has to
    /// be handled differently.
    #[inline]
    pub unsafe fn get_data_view_byte_length_word64(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        dataview: V<Object>,
        offset: V<Word64>,
        op_type: DataViewOp,
        check_for_exception: CheckForException,
    ) -> V<Word64> {
        rt::object!(
            Label<LabelBase<false, Word64>>,
            done_label =
                Label::<LabelBase<false, Word64>>::construct_assembler::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                    SelectLoweringReducer<
                        DataViewLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >,
                        >,
                    >,
                >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            type_error_label =
                Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                    SelectLoweringReducer<
                        DataViewLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >,
                        >,
                    >,
                >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        goto_if_3!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>
                    )),
                    dataview
                ),
                BranchHint::False
            ),
            type_error_label
        );
        // Case 1):
        //  - non-resizable ArrayBuffers, length-tracking and non-length-tracking
        //  - non-growable SharedArrayBuffers, length-tracking and non-length-tr.
        //  - growable SharedArrayBuffers, non-length-tracking
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::has_instance_type(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                dataview,
                                instance_types::JS_DATA_VIEW_TYPE,
                                SharedFlag::new(false),
                            ),
                            BranchHint::True,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    if !matches!(op_type, DataViewOp::ByteLength) {
                        Self::data_view_range_check(
                            this,
                            decoder,
                            offset,
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int_ptr_constant(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                0,
                            ),
                            op_type,
                            check_for_exception,
                        );
                    }
                    Self::data_view_detached_buffer_check(this, decoder, dataview, op_type, check_for_exception);
                    let view_byte_length = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_field::<
                        Word64,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        dataview,
                        &AccessBuilder::for_js_array_buffer_view_byte_length(),
                    );
                    goto_4!(this, done_label, view_byte_length);
                }
                if bound != 0 {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        // Case 2):
        // - resizable ArrayBuffers, length-tracking and non-length-tracking
        // - growable SharedArrayBuffers, length-tracking
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto_if_not::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    dataview,
                    instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE,
                    SharedFlag::new(false),
                ),
                BranchHint::True,
            ),
            type_error_label,
            rt::zeroed!(tuple_0),
        );
        if !matches!(op_type, DataViewOp::ByteLength) {
            Self::data_view_range_check(
                this,
                decoder,
                offset,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int_ptr_constant(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    0,
                ),
                op_type,
                check_for_exception,
            );
        }
        Self::data_view_detached_buffer_check(this, decoder, dataview, op_type, check_for_exception);
        let bit_field =
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_field::<Word32, (), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                dataview,
                &AccessBuilder::for_js_array_buffer_view_bit_field(),
            );
        let length_tracking = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(bit_field),
            ConstOrV::<Word32, u32>::new(<BitField<bool, 0, 1>>::MASK_BOOL),
        );
        let backed_by_rab_bit = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(bit_field),
            ConstOrV::<Word32, u32>::new(<BitField<bool, 1, 1>>::MASK_BOOL),
        );
        let buffer =
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_field::<Object, (), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                dataview,
                &AccessBuilder::for_js_array_buffer_view_buffer(),
            );
        let buffer_byte_length =
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_field::<Word64, (), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                buffer,
                &AccessBuilder::for_js_array_buffer_byte_length(),
            );
        let view_byte_offset =
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_field::<Word64, (), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                dataview,
                &AccessBuilder::for_js_array_buffer_view_byte_offset(),
            );
        // The final length for each case in Case 2) is calculated differently.
        // Case: resizable ArrayBuffers, LT and non-LT.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                // Case: growable SharedArrayBuffers, LT.
                if iteration == 2 {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConditionWithHint::new(backed_by_rab_bit, BranchHint::None),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // DataViews with resizable ArrayBuffers can go out of bounds.
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    &raw mut state,
                                );
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(length_tracking, BranchHint::None), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                rt::object!(ScopedVar<Word64, AssemblerDataViewLoweringReducerVariableReducer>, final_length = ScopedVar::<Word64, AssemblerDataViewLoweringReducerVariableReducer>::construct_const_or_v::<Self, usize, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(this, ConstOrV::<Word64, usize>::new(0)));
                                {
                                    let mut state =
                                        rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                        } else if iteration == 0
                                            && {
                                                bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint_ptr_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word64, usize>::from_v(view_byte_offset), ConstOrV::<Word64, usize>::from_v(buffer_byte_length)), BranchHint::True), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            Var::<Word64, AssemblerDataViewLoweringReducerVariableReducer>::assign::<ConstOrV<Word64, usize>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(final_length as *mut Var<Word64, AssemblerDataViewLoweringReducerVariableReducer>, ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_sub(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word64, usize>::from_v(buffer_byte_length), ConstOrV::<Word64, usize>::from_v(view_byte_offset))));
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                        }
                                        bound = false as i32;
                                        iteration += 1;
                                    }
                                }
                                Self::data_view_bounds_check(
                                    this,
                                    decoder,
                                    buffer_byte_length,
                                    view_byte_offset,
                                    op_type,
                                    check_for_exception,
                                );
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto::<
                                    LabelBase<false, Word64>,
                                    *const TupleConstOrV<ConstOrV<Word64, usize>>,
                                    TupleV<V<Word64>>,
                                    TupleConstOrV<ConstOrV<Word64, usize>>,
                                    (),
                                    List1ReducerBase,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    done_label,
                                    &TupleConstOrV::<ConstOrV<Word64, usize>>::from_word64(final_length),
                                );
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let view_byte_length =
                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_field::<
                                        Word64,
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >,
                                        )),
                                        dataview,
                                        &AccessBuilder::for_js_array_buffer_view_byte_length(),
                                    );
                                Self::data_view_bounds_check(
                                    this,
                                    decoder,
                                    buffer_byte_length,
                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_add(
                                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >,
                                        )),
                                        ConstOrV::<Word64, usize>::from_v(view_byte_offset),
                                        ConstOrV::<Word64, usize>::from_v(view_byte_length),
                                    ),
                                    op_type,
                                    check_for_exception,
                                );
                                goto_4!(this, done_label, view_byte_length);
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                } else if iteration == 1 && {
                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let gsab_length_tagged = V::<Object>::from_op_index(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::wasm_call_runtime::<
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::zone(
                                decoder as *const WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            ),
                            FunctionId::GrowableSharedArrayBufferByteLength,
                            initializer_list::of(&[buffer.base]),
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::no_context_constant(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                            ),
                            CanThrow::new(true),
                        ),
                    );
                    let gsab_length = Self::change_tagged_number_to_int_ptr(this, gsab_length_tagged);
                    rt::object!(ScopedVar<Word64, AssemblerDataViewLoweringReducerVariableReducer>, gsab_buffer_byte_length = ScopedVar::<Word64, AssemblerDataViewLoweringReducerVariableReducer>::construct_const_or_v::<Self, usize, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(this, ConstOrV::<Word64, usize>::new(0)));
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    &raw mut state,
                                );
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint_ptr_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word64, usize>::from_v(view_byte_offset), ConstOrV::<Word64, usize>::from_v(gsab_length)), BranchHint::True), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                Var::<Word64, AssemblerDataViewLoweringReducerVariableReducer>::assign::<
                                    ConstOrV<Word64, usize>,
                                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                    List1ReducerBase,
                                >(
                                    gsab_buffer_byte_length
                                        as *mut Var<Word64, AssemblerDataViewLoweringReducerVariableReducer>,
                                    ConstOrV::<Word64, usize>::from_v(
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_sub(
                                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >,
                                            )),
                                            ConstOrV::<Word64, usize>::from_v(gsab_length),
                                            ConstOrV::<Word64, usize>::from_v(view_byte_offset),
                                        ),
                                    ),
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto::<
                        LabelBase<false, Word64>,
                        *const TupleConstOrV<ConstOrV<Word64, usize>>,
                        TupleV<V<Word64>>,
                        TupleConstOrV<ConstOrV<Word64, usize>>,
                        (),
                        List1ReducerBase,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        done_label,
                        &TupleConstOrV::<ConstOrV<Word64, usize>>::from_word64(gsab_buffer_byte_length),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::unreachable::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerVariableReducer,
        >::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
        )));
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            type_error_label,
            SourceLocation::current_if_debug(),
        )
        .parts();
        Self::throw_data_view_type_error(this, decoder, dataview, op_type, check_for_exception);
        let final_view_byte_length =
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                LabelBase<false, Word64>,
                TupleBoolV<V<Word64>>,
                List1ReducerBase,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                done_label,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        final_view_byte_length
    }

    #[inline]
    pub unsafe fn call_and_maybe_catch_exception<const N: bool>(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        callee: V<CallTarget>,
        args: ConstVector<OpIndex>,
        descriptor: *const TSCallDescriptor,
        check_for_exception: CheckForException,
        effects: OpEffects,
    ) -> OpIndex {
        if matches!(check_for_exception, CheckForException::No) {
            return AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::call_lazy_frame_state::<
                AnyOrNone,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                callee,
                OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()),
                args,
                descriptor,
                effects,
            )
            .base;
        }
        let handled_in_this_frame = !decoder.is_null()
            && WasmFullDecoderTurboshaftGraphBuildingInterface::current_catch(decoder) != -1
            && matches!(check_for_exception, CheckForException::CatchInThisFrame);
        if !handled_in_this_frame
            && !matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::InlinedWithCatch)
            && matches!(HandleEffects::from_raw(N as u8), HandleEffects::No)
        {
            let mut call = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::call_lazy_frame_state::<
                AnyOrNone,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                callee,
                OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()),
                args,
                descriptor,
                effects,
            )
            .base;
            Self::maybe_set_position_to_parent(this, call, check_for_exception);
            return call;
        }
        let mut catch_block: *mut Block = std::ptr::null_mut::<Block>();
        if handled_in_this_frame {
            let current_catch = WasmFullDecoderTurboshaftGraphBuildingInterface::control_at(
                decoder,
                WasmFullDecoderTurboshaftGraphBuildingInterface::control_depth_of_current_catch(decoder),
            );
            catch_block = (*current_catch).false_or_loop_or_catch_block;
        } else if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::InlinedWithCatch) {
            catch_block = (*this).return_catch_block;
        }
        let success_block = AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerVariableReducer,
        >::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
        ));
        let mut exception_block = AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerVariableReducer,
        >::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
        ));
        let call: OpIndex;
        {
            rt::scoped!(
                optional_2<
                    CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>,
                    OptionalMoveBaseAssemblerDataViewLoweringReducer,
                >,
                scope = optional_2::<
                    CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>,
                    OptionalMoveBaseAssemblerDataViewLoweringReducer,
                >::new()
            );
            if !catch_block.is_null() {
                optional_2::<
                    CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>,
                    OptionalMoveBaseAssemblerDataViewLoweringReducer,
                >::emplace_assembler::<*mut Block>(
                    &raw mut scope, (*this).base.asm, &raw mut exception_block
                );
            }
            call = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::call_lazy_frame_state::<
                AnyOrNone,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                callee,
                OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()),
                args,
                descriptor,
                effects,
            )
            .base;
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                success_block,
            );
        }
        if !catch_block.is_null() {
            AssemblerDataViewLoweringReducerVariableReducer::bind(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                ),
                exception_block,
            );
            let exception =
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::catch_block_begin_3(rt::base_after::<
                    AssemblerData,
                    _,
                    _,
                >(
                    WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    ),
                ))
                .base;
            if handled_in_this_frame {
                Self::setup_control_flow_edge(
                    this,
                    decoder,
                    catch_block,
                    0,
                    V::<Object>::from_op_index(exception),
                    std::ptr::null_mut::<Merge<Value>>(),
                );
            } else if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::InlinedWithCatch) {
                if exception.valid() {
                    BlockPhis::add_incoming_exception((*this).return_phis, exception);
                }
            }
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                catch_block,
            );
        }
        AssemblerDataViewLoweringReducerVariableReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            ),
            success_block,
        );
        Self::maybe_set_position_to_parent(this, call, check_for_exception);
        call
    }

    #[inline]
    pub unsafe fn well_known_fast_api(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        imm: *const CallFunctionImmediate,
        args: *const Value,
        returns: *mut Value,
        check_for_exception: CheckForException,
    ) {
        let func_index = (*imm).base.index;
        let receiver = (*args.add(0)).get::<Object>();
        // TODO(14616): Fix this.
        let imports_array =
            V::<FixedArray>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                InstanceCache::trusted_instance_data((*this).instance_cache).base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::WELL_KNOWN_IMPORTS_OFFSET as i32,
            ));
        let data = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_fixed_array_element(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            imports_array,
            func_index as i32,
        );
        let mut cached_map =
            V::<Object>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                data.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmFastApiCallData, cached_map) as i32,
            ));
        rt::object!(
            Label<LabelBase_2<false>>,
            if_equal_maps =
                Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                    SelectLoweringReducer<
                        DataViewLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >,
                        >,
                    >,
                >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            if_unknown_receiver =
                Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                    SelectLoweringReducer<
                        DataViewLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >,
                        >,
                    >,
                >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        goto_if_3!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>
                    )),
                    receiver
                ),
                BranchHint::None
            ),
            if_unknown_receiver
        );
        let map = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            receiver,
            SharedFlag::new(false),
        );
        // Clear the weak bit.
        cached_map = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_word_ptr_to_tagged::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_tagged_to_word_ptr::<
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            cached_map,
                        ),
                    ),
                    ConstOrV::<Word64, usize>::new(!WEAK_HEAP_OBJECT_MASK),
                ),
            ),
        );
        goto_if_3!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>
                    )),
                    V::<MaybeObject>::from_v::<Map>(map),
                    V::<MaybeObject>::from_v::<Object>(cached_map)
                ),
                BranchHint::None
            ),
            if_equal_maps
        );
        goto!(this, if_unknown_receiver);
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            if_unknown_receiver,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let context = InstanceCache::native_context((*this).instance_cache);
        Self::call_builtin_through_jumptable_context_wasm_fast_api_call_type_check_and_update_ic(
            this,
            decoder,
            V::<Context>::from_v::<NativeContext>(context),
            initializer_list::of(&[data.base, receiver.base]),
            CheckForException::No,
        );
        goto!(this, if_equal_maps);
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            if_equal_maps,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let receiver_handle = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::adapt_local_argument::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            receiver,
        )
        .base;
        let sig = (*vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*(*decoder).base.module).functions,
            func_index as usize,
        ))
        .sig;
        let param_count = FunctionSig::parameter_count(sig);
        let callback_sig = __atomic_base::<*const MachineSignature, __cxx_atomic_base_impl<*const MachineSignature>>::to_machine_signature_ptr(&raw const (*(*(*this).env).fast_api_data.index(func_index as isize)).signature.base);
        // All normal parameters + the options as additional parameter at the end.
        let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(
            WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::zone(
                decoder as *const WasmDecoder<NoValidationTag, { DecodingMode::FunctionBody as u32 }>,
            ),
            FunctionSig::return_count(sig),
            param_count.wrapping_add(1),
        );
        if FunctionSig::return_count(sig) != 0 {
            SignatureBuilder::<MachineSignature, MachineType>::add_return(
                &raw mut builder,
                MachineSignature::get_return(callback_sig, 0),
            );
        }
        // The first parameter is the receiver. Because of the fake handle on the
        // stack the type is `pointer`.
        SignatureBuilder::<MachineSignature, MachineType>::add_param(&raw mut builder, MachineType::Pointer());
        let mut i: usize = 0;
        while i < MachineSignature::parameter_count(callback_sig) {
            SignatureBuilder::<MachineSignature, MachineType>::add_param(
                &raw mut builder,
                MachineSignature::get_param(callback_sig, i),
            );
            i += 1;
        }
        // Options object.
        SignatureBuilder::<MachineSignature, MachineType>::add_param(&raw mut builder, MachineType::Pointer());
        rt::object!(SmallVector<OpIndex, 16>, inputs = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(param_count.wrapping_add(1), rt::zeroed!(allocator<OpIndex>)));
        *<SmallVector<OpIndex, 16>>::index_mut(inputs, 0) = receiver_handle;
        rt::object!(
            Label<LabelBase_2<false>>,
            value_out_of_range =
                Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                    SelectLoweringReducer<
                        DataViewLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >,
                        >,
                    >,
                >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        for i in 1..param_count {
            *<SmallVector<OpIndex, 16>>::index_mut(inputs, i) = OpIndex::invalid();
            if FunctionSig::get_param(sig, i).base.is_ref() {
                *<SmallVector<OpIndex, 16>>::index_mut(inputs, i) =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::adapt_local_argument::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        (*args.add(i)).get::<Object>(),
                    )
                    .base;
            } else if matches!(
                MachineSignature::get_param(callback_sig, i - 1).representation(),
                MachineRepresentation::Word64
            ) {
                if WASM_I64.eq(FunctionSig::get_param(sig, i)) {
                    // If we already have an I64, then no conversion is needed neither for
                    // int64 nor uint64.
                    *<SmallVector<OpIndex, 16>>::index_mut(inputs, i) = (*args.add(i)).op.base;
                } else if MachineSignature::get_param(callback_sig, i - 1).eq(MachineType::Int64()) {
                    if WASM_F64.eq(FunctionSig::get_param(sig, i)) {
                        let truncate =
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::try_truncate_float64_to_int64::<
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                (*args.add(i)).get::<Float64>(),
                            );
                        *<SmallVector<OpIndex, 16>>::index_mut(inputs, i) =
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection_word_with_bits::<
                                Tuple<Word64, Word32>,
                                0,
                            >(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                truncate,
                            )
                            .base;
                        goto_if_3!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >
                                    )),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection::<
                                            Tuple<Word64, Word32>,
                                            1,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >
                                            )),
                                            truncate
                                        )
                                    ),
                                    ConstOrV::<Word32, u32>::new(0)
                                ),
                                BranchHint::False
                            ),
                            value_out_of_range
                        );
                    } else if WASM_I32.eq(FunctionSig::get_param(sig, i)) {
                        *<SmallVector<OpIndex, 16>>::index_mut(inputs, i) =
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_int64(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                ConstOrV::<Word32, u32>::from_v((*args.add(i)).get::<Word32>()),
                            )
                            .base;
                    } else {
                        // TODO(ahaas): Handle values that are out of range of int64.
                        let _cmp = cmp_eq_impl_value_type(FunctionSig::get_param(sig, i), WASM_F32);
                        rt::check!(_cmp, v8_fatal, c"sig->GetParam(i) == kWasmF32");
                        let truncate =
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::try_truncate_float32_to_int64::<
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                (*args.add(i)).get::<Float32>(),
                            );
                        *<SmallVector<OpIndex, 16>>::index_mut(inputs, i) =
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection_word_with_bits::<
                                Tuple<Word64, Word32>,
                                0,
                            >(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                truncate,
                            )
                            .base;
                        goto_if_3!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >
                                    )),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection::<
                                            Tuple<Word64, Word32>,
                                            1,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >
                                            )),
                                            truncate
                                        )
                                    ),
                                    ConstOrV::<Word32, u32>::new(0)
                                ),
                                BranchHint::False
                            ),
                            value_out_of_range
                        );
                    }
                } else {
                    let _cmp = cmp_eq_impl_machine_type(
                        MachineSignature::get_param(callback_sig, i - 1),
                        MachineType::Uint64(),
                    );
                    rt::check!(_cmp, v8_fatal, c"callback_sig->GetParam(i - 1) == MachineType::Uint64()");
                    if WASM_F64.eq(FunctionSig::get_param(sig, i)) {
                        let truncate =
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::try_truncate_float64_to_uint64::<
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                (*args.add(i)).get::<Float64>(),
                            );
                        *<SmallVector<OpIndex, 16>>::index_mut(inputs, i) =
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection_word_with_bits::<
                                Tuple<Word64, Word32>,
                                0,
                            >(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                truncate,
                            )
                            .base;
                        goto_if_3!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >
                                    )),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection::<
                                            Tuple<Word64, Word32>,
                                            1,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >
                                            )),
                                            truncate
                                        )
                                    ),
                                    ConstOrV::<Word32, u32>::new(0)
                                ),
                                BranchHint::False
                            ),
                            value_out_of_range
                        );
                    } else if WASM_I32.eq(FunctionSig::get_param(sig, i)) {
                        *<SmallVector<OpIndex, 16>>::index_mut(inputs, i) =
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_uint64(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                ConstOrV::<Word32, u32>::from_v((*args.add(i)).get::<Word32>()),
                            )
                            .base;
                    } else {
                        // TODO(ahaas): Handle values that are out of range of int64.
                        let _cmp = cmp_eq_impl_value_type(FunctionSig::get_param(sig, i), WASM_F32);
                        rt::check!(_cmp, v8_fatal, c"sig->GetParam(i) == kWasmF32");
                        let truncate =
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::try_truncate_float32_to_uint64::<
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                (*args.add(i)).get::<Float32>(),
                            );
                        *<SmallVector<OpIndex, 16>>::index_mut(inputs, i) =
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection_word_with_bits::<
                                Tuple<Word64, Word32>,
                                0,
                            >(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                truncate,
                            )
                            .base;
                        goto_if_3!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >
                                    )),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection::<
                                            Tuple<Word64, Word32>,
                                            1,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >
                                            )),
                                            truncate
                                        )
                                    ),
                                    ConstOrV::<Word32, u32>::new(0)
                                ),
                                BranchHint::False
                            ),
                            value_out_of_range
                        );
                    }
                }
            } else {
                *<SmallVector<OpIndex, 16>>::index_mut(inputs, i) = (*args.add(i)).op.base;
            }
        }
        let align = align_of::<FastApiCallbackOptions>() as i32;
        let size = size_of::<FastApiCallbackOptions>() as i32;
        let options_object = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::stack_slot::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            size,
            align,
            false,
        )
        .base;
        const {
            assert!(
                size_of::<*mut Isolate>() == size_of::<isize>(),
                "We expected 'isolate' to be pointer sized, but it is not."
            )
        };
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            options_object,
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::isolate_field::<(), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                IsolateFieldId::IsolateAddress,
            ),
            MemoryRepresentation::uint_ptr(),
            offset_of!(FastApiCallbackOptions, isolate) as i32,
        );
        let callback_data =
            V::<Object>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                data.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmFastApiCallData, callback_data) as i32,
            ));
        let data_argument_to_pass = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::adapt_local_argument::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            callback_data,
        );
        let data_offset: usize = offset_of!(FastApiCallbackOptions, data);
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            options_object,
            data_argument_to_pass.base,
            MemoryRepresentation::uint_ptr(),
            data_offset as i32,
        );
        *<SmallVector<OpIndex, 16>>::index_mut(inputs, param_count) = options_object;
        let call_descriptor = Linkage::get_simplified_c_descriptor(
            AssemblerDataViewLoweringReducerVariableReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            SignatureBuilder::<MachineSignature, MachineType>::get(&raw const builder),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        ) as *const CallDescriptor;
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            CanThrow::new(false),
            LazyDeoptOnThrow::new(false),
            AssemblerDataViewLoweringReducerVariableReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let target_address = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::external_constant::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ExternalReference::create_usize(
                __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                    &raw const (*(*(*this).env).fast_api_data.index(func_index as isize)).target.base.base,
                    MEMORY_ORDER_RELAXED,
                ),
                ExternalReferenceType::FAST_C_CALL,
            ),
        );
        let native_context =
            V::<Context>::from_v::<NativeContext>(InstanceCache::native_context((*this).instance_cache));
        let context_address =
            V::<Word64>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::isolate_field::<
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                IsolateFieldId::Context,
            ));
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::store::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            context_address.base,
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_heap_object_to_word_ptr_2::<(), ()>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                V::<HeapObject>::from_v::<Context>(native_context),
            )
            .base,
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::uint_ptr(),
            WriteBarrierKind::NoWriteBarrier,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        let pair { first: old_sp, second: old_limit } = WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerVariableReducer,
        >::build_switch_to_the_central_stack_if_needed::<
            List1ReducerBase,
            (),
            (),
        >(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
        );
        let mut ret_val = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::call_lazy_frame_state::<
            AnyOrNone,
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            V::<CallTarget>::from_op_index(target_address),
            OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()),
            vector_of::<SmallVector<OpIndex, 16>, OpIndex>(inputs).to_op_index_vector(),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base;
        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::build_switch_back_from_central_stack::<
            List1ReducerBase,
            (),
            (),
        >(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>, old_sp, old_limit);
        let exception = V::<Object>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::isolate_field::<(), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                IsolateFieldId::Exception,
            ),
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::any_uncompressed_tagged(),
            0,
        ));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if_not(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_root_constant(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                exception,
                                RootIndex::TheHoleValue,
                            ),
                            BranchHint::True,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Self::call_builtin_through_jumptable_wasm_propagate_exception(
                        this,
                        decoder,
                        initializer_list::<OpIndex>::new(),
                        check_for_exception,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        if MachineSignature::return_count(callback_sig) > 0 {
            if MachineSignature::get_return(callback_sig, 0).eq(MachineType::Bool()) {
                ret_val = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    V::<Word>::from_op_index(ret_val),
                    V::<Word>::from_v::<Word32>(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            0xff,
                        ),
                    ),
                    WordRepresentation::word32(),
                )
                .base;
            } else if MachineSignature::get_return(callback_sig, 0).eq(MachineType::Int64()) {
                if WASM_F64.eq(FunctionSig::get_return(sig, 0)) {
                    ret_val = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int64_to_float64(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word64, usize>::from_op_index(ret_val),
                    )
                    .base;
                } else if WASM_I32.eq(FunctionSig::get_return(sig, 0)) {
                    ret_val = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word64, usize>::from_op_index(ret_val),
                    )
                    .base;
                } else if WASM_F32.eq(FunctionSig::get_return(sig, 0)) {
                    ret_val = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int64_to_float32::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word64, usize>::from_op_index(ret_val),
                    )
                    .base;
                }
            } else if MachineSignature::get_return(callback_sig, 0).eq(MachineType::Uint64()) {
                if WASM_F64.eq(FunctionSig::get_return(sig, 0)) {
                    ret_val = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint64_to_float64(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word64, usize>::from_op_index(ret_val),
                    )
                    .base;
                } else if WASM_I32.eq(FunctionSig::get_return(sig, 0)) {
                    ret_val = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word64, usize>::from_op_index(ret_val),
                    )
                    .base;
                } else if WASM_F32.eq(FunctionSig::get_return(sig, 0)) {
                    ret_val = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint64_to_float32(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word64, usize>::from_op_index(ret_val),
                    )
                    .base;
                }
            }
        }
        let mut result_var = Variable::new();
        if FunctionSig::return_count(sig) != 0 {
            result_var = VariableReducer::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            >::new_variable(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::representation_for(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    FunctionSig::get_return(sig, 0).base,
                )
                .base,
            );
            VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>::set_variable::<AssemblerDataViewLoweringReducerVariableReducer>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), result_var, ret_val);
        }
        rt::object!(
            Label<LabelBase_2<false>>,
            done = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerDataViewLoweringReducerVariableReducer,
                SelectLoweringReducer<
                    DataViewLoweringReducer<
                        VariableReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >,
                    >,
                >,
            >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        goto!(this, done);
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            value_out_of_range,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let pair { first: target, second: implicit_arg } =
            Self::build_imported_function_target_and_implicit_arg(this, decoder, (*imm).base.index);
        Self::build_wasm_call(
            this,
            decoder,
            (*imm).sig,
            V::<CallTarget>::from_v::<Word32>(target),
            implicit_arg,
            args,
            returns,
            WasmCallKind::WasmIndirectFunction,
            check_for_exception,
        );
        if FunctionSig::return_count(sig) != 0 {
            VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>::set_variable::<AssemblerDataViewLoweringReducerVariableReducer>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), result_var, (*returns.add(0)).op.base);
        }
        goto!(this, done);
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts();
        if FunctionSig::return_count(sig) != 0 {
            (*returns.add(0)).op = V::<Any>::from_op_index(VariableReducer::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            >::get_variable(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                result_var,
            ));
        }
    }

    #[inline]
    pub unsafe fn handle_well_known_import(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        imm: *const CallFunctionImmediate,
        args: *const Value,
        returns: *mut Value,
        check_for_exception: CheckForException,
    ) -> bool {
        let index = (*imm).base.index;
        if (*decoder).base.module.is_null() {
            // Only needed for tests.
            return false;
        }
        let well_known_imports =
            &raw const (*((*decoder).base.module as *mut WasmModule)).type_feedback.well_known_imports;
        let imported_op = (*well_known_imports).get(index as i32);
        let mut result = OpIndex::new();
        match imported_op {
            WellKnownImport::Uninstantiated | WellKnownImport::Generic | WellKnownImport::LinkError => return false,
            // Custom Descriptors proposal.
            // These are more relevant for Liftoff than for Turbofan.
            WellKnownImport::ConfigureAllPrototypes => return false,
            // JS String Builtins proposal.
            WellKnownImport::StringCast | WellKnownImport::StringCastShared => {
                result = Self::extern_ref_to_string(this, *args.add(0), false).base;
            }
            WellKnownImport::StringTest | WellKnownImport::StringTestShared => {
                result = Self::is_extern_ref_string(this, *args.add(0)).base;
            }
            WellKnownImport::StringCharCodeAt | WellKnownImport::StringCharCodeAtShared => {
                let string = Self::extern_ref_to_string(this, *args.add(0), false);
                let view = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::string_as_wtf16(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    string,
                );
                // TODO(14108): Annotate `view`'s type.
                result = Self::get_code_unit_impl(this, decoder, view, (*args.add(1)).get::<Word32>()).base;
            }
            WellKnownImport::StringCodePointAt | WellKnownImport::StringCodePointAtShared => {
                let string = Self::extern_ref_to_string(this, *args.add(0), false);
                let view = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::string_as_wtf16(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    string,
                );
                // TODO(14108): Annotate `view`'s type.
                result = Self::string_code_point_at(this, decoder, view, (*args.add(1)).get::<Word32>()).base;
            }
            WellKnownImport::StringCompare | WellKnownImport::StringCompareShared => {
                let a_string = Self::extern_ref_to_string(this, *args.add(0), false);
                let b_string = Self::extern_ref_to_string(this, *args.add(1), false);
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::untag_smi_smi_2::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    Self::call_builtin_through_jumptable_wasm_string_compare(
                        this,
                        decoder,
                        initializer_list::of(&[a_string.base, b_string.base]),
                        CheckForException::No,
                    ),
                )
                .base;
            }
            WellKnownImport::StringConcat => {
                let head_string = Self::extern_ref_to_string(this, *args.add(0), false);
                let tail_string = Self::extern_ref_to_string(this, *args.add(1), false);
                let native_context =
                    V::<HeapObject>::from_v::<NativeContext>(InstanceCache::native_context((*this).instance_cache));
                let result_value = Self::call_builtin_through_jumptable_context_wasm_string_add_no_map_check(
                    this,
                    decoder,
                    V::<Context>::cast::<HeapObject>(native_context),
                    initializer_list::of(&[head_string.base, tail_string.base]),
                    check_for_exception,
                );
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                    String,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    result_value,
                    WASM_REF_EXTERN_STRING.base.to_value_type(),
                )
                .base;
            }
            WellKnownImport::StringConcatShared => {
                let head_string = Self::extern_ref_to_string(this, *args.add(0), false);
                let tail_string = Self::extern_ref_to_string(this, *args.add(1), false);
                let result_value = Self::call_builtin_through_jumptable_wasm_string_add_no_map_check_shared(
                    this,
                    decoder,
                    initializer_list::of(&[head_string.base, tail_string.base]),
                    check_for_exception,
                );
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                    String,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    result_value,
                    WASM_REF_SHARED_EXTERN_STRING.base.to_value_type(),
                )
                .base;
            }
            WellKnownImport::StringEquals | WellKnownImport::StringEqualsShared => {
                // Using nullable type guards here because this instruction needs to
                // handle {null} without trapping.
                let a_string = Self::extern_ref_to_string(this, *args.add(0), NULL_SUCCEEDS);
                let b_string = Self::extern_ref_to_string(this, *args.add(1), NULL_SUCCEEDS);
                result = Self::string_eq_impl(
                    this,
                    decoder,
                    a_string,
                    b_string,
                    WASM_EXTERN_REF.base.to_value_type(),
                    WASM_EXTERN_REF.base.to_value_type(),
                )
                .base;
            }
            WellKnownImport::StringFromCharCode => {
                let capped = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v((*args.add(0)).get::<Word32>()),
                    ConstOrV::<Word32, u32>::new(0xFFFF),
                );
                // shared
                let result_value = Self::call_builtin_through_jumptable_wasm_string_from_code_point(
                    this,
                    decoder,
                    initializer_list::of(&[
                        capped.base,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::smi_constant(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            Smi::from_int(0),
                        )
                        .base,
                    ]),
                    CheckForException::No,
                );
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                    String,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    result_value,
                    WASM_REF_EXTERN_STRING.base.to_value_type(),
                )
                .base;
            }
            WellKnownImport::StringFromCharCodeShared => {
                let capped = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v((*args.add(0)).get::<Word32>()),
                    ConstOrV::<Word32, u32>::new(0xFFFF),
                );
                // shared
                let result_value = Self::call_builtin_through_jumptable_wasm_string_from_code_point(
                    this,
                    decoder,
                    initializer_list::of(&[
                        capped.base,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::smi_constant(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            Smi::from_int(1),
                        )
                        .base,
                    ]),
                    CheckForException::No,
                );
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                    String,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    result_value,
                    WASM_REF_SHARED_EXTERN_STRING.base.to_value_type(),
                )
                .base;
            }
            WellKnownImport::StringFromCodePoint => {
                // shared
                let result_value = Self::call_builtin_through_jumptable_wasm_string_from_code_point(
                    this,
                    decoder,
                    initializer_list::of(&[
                        (*args.add(0)).get::<Word32>().base,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::smi_constant(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            Smi::from_int(0),
                        )
                        .base,
                    ]),
                    CheckForException::No,
                );
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                    String,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    result_value,
                    WASM_REF_EXTERN_STRING.base.to_value_type(),
                )
                .base;
            }
            WellKnownImport::StringFromCodePointShared => {
                // shared
                let result_value = Self::call_builtin_through_jumptable_wasm_string_from_code_point(
                    this,
                    decoder,
                    initializer_list::of(&[
                        (*args.add(0)).op.base,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::smi_constant(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            Smi::from_int(1),
                        )
                        .base,
                    ]),
                    CheckForException::No,
                );
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                    String,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    result_value,
                    WASM_REF_SHARED_EXTERN_STRING.base.to_value_type(),
                )
                .base;
            }
            WellKnownImport::StringFromWtf16Array => {
                let config: i32 = 0;
                let result_value = Self::call_builtin_through_jumptable_wasm_string_new_wtf16_array(
                    this,
                    decoder,
                    initializer_list::of(&[
                        V::<WasmArray>::cast::<Object>(Self::null_check(
                            this,
                            *args.add(0),
                            trap_id::TRAP_NULL_DEREFERENCE,
                        ))
                        .base,
                        (*args.add(1)).op.base,
                        (*args.add(2)).op.base,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::smi_constant(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            Smi::from_int(config),
                        )
                        .base,
                    ]),
                    CheckForException::No,
                );
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                    String,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    result_value,
                    WASM_REF_EXTERN_STRING.base.to_value_type(),
                )
                .base;
            }
            WellKnownImport::StringFromWtf16ArrayShared => {
                let config: i32 = 24;
                let result_value = Self::call_builtin_through_jumptable_wasm_string_new_wtf16_array(
                    this,
                    decoder,
                    initializer_list::of(&[
                        V::<WasmArray>::cast::<Object>(Self::null_check(
                            this,
                            *args.add(0),
                            trap_id::TRAP_NULL_DEREFERENCE,
                        ))
                        .base,
                        (*args.add(1)).op.base,
                        (*args.add(2)).op.base,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::smi_constant(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            Smi::from_int(config),
                        )
                        .base,
                    ]),
                    CheckForException::No,
                );
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                    String,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    result_value,
                    WASM_REF_SHARED_EXTERN_STRING.base.to_value_type(),
                )
                .base;
            }
            WellKnownImport::StringFromUtf8Array => {
                result = Self::string_new_wtf8_array_impl(
                    this,
                    decoder,
                    Utf8Variant::LossyUtf8,
                    args.add(0),
                    args.add(1),
                    args.add(2),
                    WASM_REF_EXTERN_STRING.base.to_value_type(),
                )
                .base;
            }
            WellKnownImport::StringFromUtf8ArrayShared => {
                // TODO(448741522): If needed, special-case the array being an
                // array.new_data, like string_new_wtf8_array_impl.
                let config: i32 = 27;
                let builtin_result = V::<Object>::from_v::<Union<String, WasmNull>>(
                    Self::call_builtin_through_jumptable_wasm_string_new_wtf8_array(
                        this,
                        decoder,
                        initializer_list::of(&[
                            (*args.add(1)).op.base,
                            (*args.add(2)).op.base,
                            V::<WasmArray>::cast::<Object>(Self::null_check(
                                this,
                                *args.add(0),
                                trap_id::TRAP_NULL_DEREFERENCE,
                            ))
                            .base,
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::smi_constant(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                Smi::from_int(config),
                            )
                            .base,
                        ]),
                        CheckForException::No,
                    ),
                );
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                    Object,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    builtin_result,
                    WASM_REF_SHARED_EXTERN_STRING.base.to_value_type(),
                )
                .base;
            }
            WellKnownImport::StringIntoUtf8Array | WellKnownImport::StringIntoUtf8ArrayShared => {
                let string = Self::extern_ref_to_string(this, *args.add(0), false);
                result = Self::string_encode_wtf8_array_impl(
                    this,
                    decoder,
                    Utf8Variant::LossyUtf8,
                    string,
                    V::<WasmArray>::cast::<Object>(Self::null_check(
                        this,
                        *args.add(1),
                        trap_id::TRAP_NULL_DEREFERENCE,
                    )),
                    (*args.add(2)).get::<Word32>(),
                );
            }
            WellKnownImport::StringToUtf8Array | WellKnownImport::StringToUtf8ArrayShared => {
                let string = Self::extern_ref_to_string(this, *args.add(0), false);
                let shared_value = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    if matches!(imported_op, WellKnownImport::StringToUtf8ArrayShared) { 1 } else { 0 },
                );
                let result_value = Self::call_builtin_through_jumptable_wasm_string_to_utf8_array(
                    this,
                    decoder,
                    initializer_list::of(&[string.base, shared_value.base]),
                    CheckForException::No,
                );
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                    WasmArray,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    result_value,
                    (*returns.add(0)).base.type_,
                )
                .base;
            }
            WellKnownImport::StringLength | WellKnownImport::StringLengthShared => {
                let string = V::<Object>::from_v::<String>(Self::extern_ref_to_string(this, *args.add(0), false));
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_field::<
                    Word32,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    string,
                    &AccessBuilder::for_string_length(),
                )
                .base;
            }
            WellKnownImport::StringMeasureUtf8 | WellKnownImport::StringMeasureUtf8Shared => {
                let string = Self::extern_ref_to_string(this, *args.add(0), false);
                result = Self::string_measure_wtf8_impl(this, decoder, Utf8Variant::LossyUtf8, string);
            }
            WellKnownImport::StringSubstring => {
                let string = Self::extern_ref_to_string(this, *args.add(0), false);
                let view = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::string_as_wtf16(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    string,
                );
                // TODO(12868): Consider annotating {view}'s type when the typing story
                //              for string views has been settled.
                let result_value = Self::call_builtin_through_jumptable_wasm_string_view_wtf16_slice(
                    this,
                    decoder,
                    initializer_list::of(&[view.base, (*args.add(1)).op.base, (*args.add(2)).op.base]),
                    CheckForException::No,
                );
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                    String,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    result_value,
                    WASM_REF_EXTERN_STRING.base.to_value_type(),
                )
                .base;
            }
            WellKnownImport::StringSubstringShared => {
                let string = Self::extern_ref_to_string(this, *args.add(0), false);
                // We do not have to flatten the string; shared strings are always flat.
                let result_value = Self::call_builtin_through_jumptable_wasm_string_slice_shared(
                    this,
                    decoder,
                    initializer_list::of(&[string.base, (*args.add(1)).op.base, (*args.add(2)).op.base]),
                    CheckForException::No,
                );
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                    String,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    result_value,
                    WASM_REF_SHARED_EXTERN_STRING.base.to_value_type(),
                )
                .base;
            }
            WellKnownImport::StringToWtf16Array | WellKnownImport::StringToWtf16ArrayShared => {
                let string = Self::extern_ref_to_string(this, *args.add(0), false);
                result = Self::call_builtin_through_jumptable_wasm_string_encode_wtf16_array(
                    this,
                    decoder,
                    initializer_list::of(&[
                        string.base,
                        V::<WasmArray>::cast::<Object>(Self::null_check(
                            this,
                            *args.add(1),
                            trap_id::TRAP_NULL_DEREFERENCE,
                        ))
                        .base,
                        (*args.add(2)).op.base,
                    ]),
                    CheckForException::No,
                )
                .base;
            }
            // Other string-related imports.
            WellKnownImport::DoubleToString => {
                let result_value = Self::call_builtin_through_jumptable_wasm_float64_to_string(
                    this,
                    decoder,
                    initializer_list::of(&[(*args.add(0)).get::<Float64>().base]),
                    CheckForException::No,
                );
                result = Self::annotate_as_string::<String>(this, result_value, (*returns.add(0)).base.type_).base;
            }
            WellKnownImport::IntToString => {
                let result_value = Self::call_builtin_through_jumptable_wasm_int_to_string(
                    this,
                    decoder,
                    initializer_list::of(&[(*args.add(0)).get::<Word32>().base, (*args.add(1)).op.base]),
                    check_for_exception,
                );
                result = Self::annotate_as_string::<String>(this, result_value, (*returns.add(0)).base.type_).base;
            }
            WellKnownImport::ParseFloat => {
                if (*args.add(0)).base.type_.base.is_nullable() {
                    rt::object!(
                        Label<LabelBase<false, Float64>>,
                        done = Label::<LabelBase<false, Float64>>::construct_assembler::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                            SelectLoweringReducer<
                                DataViewLoweringReducer<
                                    VariableReducer<
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                        >,
                                    >,
                                >,
                            >,
                        >(
                            (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto_if::<
                        LabelBase<false, Float64>,
                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                        TupleV<V<Float64>>,
                        TupleConstOrV<ConstOrV<Float64, f64>>,
                        (),
                        List1ReducerBase,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_null(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                (*args.add(0)).get::<Object>(),
                                (*args.add(0)).base.type_,
                            ),
                            BranchHint::None,
                        ),
                        done,
                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_constant_f64_2::<
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                f64::NAN,
                            ),
                        ),
                    );
                    let not_null_res = Self::call_builtin_through_jumptable_wasm_string_to_double(
                        this,
                        decoder,
                        initializer_list::of(&[(*args.add(0)).get::<String>().base]),
                        CheckForException::No,
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto::<
                        LabelBase<false, Float64>,
                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                        TupleV<V<Float64>>,
                        TupleConstOrV<ConstOrV<Float64, f64>>,
                        (),
                        List1ReducerBase,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        done,
                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(not_null_res),
                    );
                    let result_f64 =
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                            LabelBase<false, Float64>,
                            TupleBoolV<V<Float64>>,
                            List1ReducerBase,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                    result = result_f64.base;
                } else {
                    result = Self::call_builtin_through_jumptable_wasm_string_to_double(
                        this,
                        decoder,
                        initializer_list::of(&[(*args.add(0)).get::<String>().base]),
                        CheckForException::No,
                    )
                    .base;
                }
            }
            WellKnownImport::StringIndexOf => {
                let string = (*args.add(0)).get::<String>();
                let mut search = (*args.add(1)).get::<String>();
                let start = (*args.add(2)).get::<Word32>();
                // If string is null, throw.
                if (*args.add(0)).base.type_.base.is_nullable() {
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    &raw mut state,
                                );
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_null(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), V::<Object>::from_v::<String>(string), (*args.add(0)).base.type_), BranchHint::None), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                Self::call_builtin_through_jumptable_throw_index_of_called_on_null(
                                    this,
                                    decoder,
                                    initializer_list::<OpIndex>::new(),
                                    check_for_exception,
                                );
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::unreachable::<
                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                    (),
                                    (),
                                    (),
                                >(rt::base_after::<AssemblerData, _, _>(
                                    WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    ),
                                ));
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                // If search is null, replace it with "null".
                if (*args.add(1)).base.type_.base.is_nullable() {
                    rt::object!(
                        Label<LabelBase<false, String>>,
                        search_done_label =
                            Label::<LabelBase<false, String>>::construct_assembler::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                                SelectLoweringReducer<
                                    DataViewLoweringReducer<
                                        VariableReducer<
                                            EmitProjectionReducer<
                                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                            >,
                                        >,
                                    >,
                                >,
                            >(
                                (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto_if_not::<
                        LabelBase<false, String>,
                        *const TupleV<V<String>>,
                        TupleV<V<String>>,
                        TupleV<V<String>>,
                        (),
                        List1ReducerBase,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_null(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                V::<Object>::from_v::<String>(search),
                                (*args.add(1)).base.type_,
                            ),
                            BranchHint::None,
                        ),
                        search_done_label,
                        &TupleV::<V<String>>::from_u(search),
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto::<
                        LabelBase<false, String>,
                        *const TupleV<V<String>>,
                        TupleV<V<String>>,
                        TupleV<V<String>>,
                        (),
                        List1ReducerBase,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        search_done_label,
                        &TupleV::<V<String>>::from_u_2::<V<InternalizedString>, InternalizedString>(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::root_constant::<
                                InternalizedString,
                                { RootIndex::KnullString as u16 },
                            >(rt::base_after::<AssemblerData, _, _>(
                                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                ),
                            )),
                        ),
                    );
                    let search_value =
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                            LabelBase<false, String>,
                            TupleBoolV<V<String>>,
                            List1ReducerBase,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            search_done_label,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                    search = search_value;
                }
                result = Self::get_string_index_of(this, decoder, string, search, start).base;
            }
            WellKnownImport::StringIndexOfImported => {
                // As the `string` and `search` parameters are externrefs, we have to
                // make sure they are strings. To enforce this, we inline only if a
                // (successful) `"js-string":"cast"` was performed before.
                if !(Self::is_explicit_string_cast(this, *args.add(0))
                    && Self::is_explicit_string_cast(this, *args.add(1)))
                {
                    return false;
                }
                let string = (*args.add(0)).get::<String>();
                let mut search = (*args.add(1)).get::<String>();
                let start = (*args.add(2)).get::<Word32>();
                result = Self::get_string_index_of(this, decoder, string, search, start).base;
            }
            WellKnownImport::StringToLocaleLowerCaseStringref => {
                // TODO(14108): Implement.
                return false;
            }
            WellKnownImport::StringToLowerCaseStringref => {
                let string = (*args.add(0)).get::<String>();
                if (*args.add(0)).base.type_.base.is_nullable() {
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    &raw mut state,
                                );
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_null(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), V::<Object>::from_v::<String>(string), (*args.add(0)).base.type_), BranchHint::None), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                Self::call_builtin_through_jumptable_throw_to_lower_case_called_on_null(
                                    this,
                                    decoder,
                                    initializer_list::<OpIndex>::new(),
                                    check_for_exception,
                                );
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::unreachable::<
                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                    (),
                                    (),
                                    (),
                                >(rt::base_after::<AssemblerData, _, _>(
                                    WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    ),
                                ));
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                let result_value = Self::call_string_to_lowercase(
                    this,
                    decoder,
                    string,
                    V::<Context>::from_v::<NativeContext>(InstanceCache::native_context((*this).instance_cache)),
                    check_for_exception,
                );
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                    String,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    result_value,
                    WASM_REF_STRING.base.to_value_type(),
                )
                .base;
            }
            WellKnownImport::StringToLowerCaseImported => {
                // We have to make sure that the externref `string` parameter is a
                // string. To enforce this, we inline only if a (successful)
                // `"js-string":"cast"` was performed before.

                if !Self::is_explicit_string_cast(this, *args.add(0)) {
                    return false;
                }
                let string = (*args.add(0)).get::<String>();
                let result_value = Self::call_string_to_lowercase(
                    this,
                    decoder,
                    string,
                    V::<Context>::from_v::<NativeContext>(InstanceCache::native_context((*this).instance_cache)),
                    check_for_exception,
                );
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                    String,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    result_value,
                    WASM_REF_EXTERN_STRING.base.to_value_type(),
                )
                .base;
            }
            // DataView related imports.
            // Note that we don't support DataView imports for resizable ArrayBuffers.
            WellKnownImport::DataViewGetBigInt64 => {
                result = Self::data_view_getter(this, decoder, args, DataViewOp::GetBigInt64, check_for_exception);
            }
            WellKnownImport::DataViewGetBigUint64 => {
                result = Self::data_view_getter(this, decoder, args, DataViewOp::GetBigUint64, check_for_exception);
            }
            WellKnownImport::DataViewGetFloat32 => {
                result = Self::data_view_getter(this, decoder, args, DataViewOp::GetFloat32, check_for_exception);
            }
            WellKnownImport::DataViewGetFloat64 => {
                result = Self::data_view_getter(this, decoder, args, DataViewOp::GetFloat64, check_for_exception);
            }
            WellKnownImport::DataViewGetInt8 => {
                result = Self::data_view_getter(this, decoder, args, DataViewOp::GetInt8, check_for_exception);
            }
            WellKnownImport::DataViewGetInt16 => {
                result = Self::data_view_getter(this, decoder, args, DataViewOp::GetInt16, check_for_exception);
            }
            WellKnownImport::DataViewGetInt32 => {
                result = Self::data_view_getter(this, decoder, args, DataViewOp::GetInt32, check_for_exception);
            }
            WellKnownImport::DataViewGetUint8 => {
                result = Self::data_view_getter(this, decoder, args, DataViewOp::GetUint8, check_for_exception);
            }
            WellKnownImport::DataViewGetUint16 => {
                result = Self::data_view_getter(this, decoder, args, DataViewOp::GetUint16, check_for_exception);
            }
            WellKnownImport::DataViewGetUint32 => {
                result = Self::data_view_getter(this, decoder, args, DataViewOp::GetUint32, check_for_exception);
            }
            WellKnownImport::DataViewSetBigInt64 => {
                Self::data_view_setter(this, decoder, args, DataViewOp::SetBigInt64, check_for_exception);
            }
            WellKnownImport::DataViewSetBigUint64 => {
                Self::data_view_setter(this, decoder, args, DataViewOp::SetBigUint64, check_for_exception);
            }
            WellKnownImport::DataViewSetFloat32 => {
                Self::data_view_setter(this, decoder, args, DataViewOp::SetFloat32, check_for_exception);
            }
            WellKnownImport::DataViewSetFloat64 => {
                Self::data_view_setter(this, decoder, args, DataViewOp::SetFloat64, check_for_exception);
            }
            WellKnownImport::DataViewSetInt8 => {
                Self::data_view_setter(this, decoder, args, DataViewOp::SetInt8, check_for_exception);
            }
            WellKnownImport::DataViewSetInt16 => {
                Self::data_view_setter(this, decoder, args, DataViewOp::SetInt16, check_for_exception);
            }
            WellKnownImport::DataViewSetInt32 => {
                Self::data_view_setter(this, decoder, args, DataViewOp::SetInt32, check_for_exception);
            }
            WellKnownImport::DataViewSetUint8 => {
                Self::data_view_setter(this, decoder, args, DataViewOp::SetUint8, check_for_exception);
            }
            WellKnownImport::DataViewSetUint16 => {
                Self::data_view_setter(this, decoder, args, DataViewOp::SetUint16, check_for_exception);
            }
            WellKnownImport::DataViewSetUint32 => {
                Self::data_view_setter(this, decoder, args, DataViewOp::SetUint32, check_for_exception);
            }
            WellKnownImport::DataViewByteLength => {
                let dataview = (*args.add(0)).get::<Object>();
                let view_byte_length = Self::get_data_view_byte_length(
                    this,
                    decoder,
                    dataview,
                    DataViewOp::ByteLength,
                    check_for_exception,
                );
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int64_to_float64(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int_ptr_to_int64(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            view_byte_length,
                        ),
                    ),
                )
                .base;
            }
            // Math functions.
            WellKnownImport::MathF64Acos => {
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_acos::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_v((*args.add(0)).get::<Float64>()),
                )
                .base;
            }
            WellKnownImport::MathF64Asin => {
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_asin::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_v((*args.add(0)).get::<Float64>()),
                )
                .base;
            }
            WellKnownImport::MathF64Atan => {
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_atan::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_v((*args.add(0)).get::<Float64>()),
                )
                .base;
            }
            WellKnownImport::MathF64Atan2 => {
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_atan2::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_v((*args.add(0)).get::<Float64>()),
                    ConstOrV::<Float64, f64>::from_v((*args.add(1)).get::<Float64>()),
                )
                .base;
            }
            WellKnownImport::MathF64Cos => {
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_cos::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_v((*args.add(0)).get::<Float64>()),
                )
                .base;
            }
            WellKnownImport::MathF64Sin => {
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_sin::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_v((*args.add(0)).get::<Float64>()),
                )
                .base;
            }
            WellKnownImport::MathF64Tan => {
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_tan::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_v((*args.add(0)).get::<Float64>()),
                )
                .base;
            }
            WellKnownImport::MathF64Exp => {
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_exp::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_v((*args.add(0)).get::<Float64>()),
                )
                .base;
            }
            WellKnownImport::MathF64Log => {
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_log::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_v((*args.add(0)).get::<Float64>()),
                )
                .base;
            }
            WellKnownImport::MathF64Pow => {
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_power::<
                    (),
                    (),
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_v((*args.add(0)).get::<Float64>()),
                    ConstOrV::<Float64, f64>::from_v((*args.add(1)).get::<Float64>()),
                )
                .base;
            }
            WellKnownImport::MathF64Sqrt => {
                result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_sqrt::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_v((*args.add(0)).get::<Float64>()),
                )
                .base;
            }
            // Fast API calls.
            WellKnownImport::FastAPICall => {
                Self::well_known_fast_api(this, decoder, imm, args, returns, check_for_exception);
                result = (*returns.add(0)).op.base;
            }
        }
        if V8_FLAGS.trace_wasm_inlining.to_bool() {
            print_f(
                c"[function %d: call to %d is well-known %s]\n".as_ptr(),
                rt::va!((*this).func_index, index, well_known_import_name(imported_op)),
            );
        }
        if !(*(*this).assumptions).to_bool() {
            {
                rt::temp!(t, unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>);
                *t.p() = make_unique::<
                    AssumptionsJournal,
                    unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>,
                >(AssumptionsJournal::new());
                let a = t.live();
                unique_ptr::<AssumptionsJournal, default_delete<AssumptionsJournal>>::assign_move_unique_ptr(
                    (*this).assumptions,
                    a,
                );
            }
        }
        AssumptionsJournal::record_assumption((*(*this).assumptions).arrow(), index, imported_op);
        (*returns.add(0)).op = V::<Any>::from_op_index(result);
        true
    }
}

impl TurboshaftGraphBuildingInterface {
    #[inline]
    pub unsafe fn return_call(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        imm: *const CallFunctionImmediate,
        args: *const Value,
    ) {
        (*this).feedback_slot = (*this).feedback_slot.wrapping_add(1);
        if (*imm).base.index < (*(*decoder).base.module).num_imported_functions {
            // Mirror call_direct: a well-known import (e.g. a js-string builtin) in
            // tail position can be lowered inline and its single result returned
            // directly, instead of always going through a wasm-to-js bridge stub.
            if FunctionSig::return_count((*imm).sig) == 1 {
                let mut wki_return = Value::new_mutrtcvoid_value_type(
                    &mut std::ptr::null_mut::<rt::c_void>(),
                    FunctionSig::get_return((*imm).sig, 0),
                );
                let check_for_exception: CheckForException = if matches!(
                    (*this).mode,
                    TurboshaftGraphBuildingInterfaceMode::Regular
                        | TurboshaftGraphBuildingInterfaceMode::InlinedTailCall
                ) {
                    CheckForException::No
                } else {
                    CheckForException::CatchInParentFrame
                };
                if Self::handle_well_known_import(this, decoder, imm, args, &raw mut wki_return, check_for_exception) {
                    if matches!(
                        (*this).mode,
                        TurboshaftGraphBuildingInterfaceMode::Regular
                            | TurboshaftGraphBuildingInterfaceMode::InlinedTailCall
                    ) {
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::return_word32_2::<
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                0,
                            ),
                            vector_of_initializer_list::<V<Any>>(initializer_list::of(&[wki_return.op]))
                                .to_op_index_vector(),
                        );
                    } else if !AssemblerDataViewLoweringReducerVariableReducer::generating_unreachable_operations(
                        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        ),
                    ) {
                        BlockPhis::add_input_for_phi((*this).return_phis, 0, wki_return.op.base);
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            (*this).return_block,
                        );
                    }
                    return;
                }
            }
            let pair { first: target, second: implicit_arg } =
                Self::build_imported_function_target_and_implicit_arg(this, decoder, (*imm).base.index);
            Self::build_wasm_maybe_return_call(
                this,
                decoder,
                (*imm).sig,
                V::<CallTarget>::from_v::<Word32>(target),
                implicit_arg,
                args,
                WasmCallKind::WasmIndirectFunction,
            );
        } else {
            // Locally defined function.
            if Self::should_inline(
                this,
                decoder,
                (*this).feedback_slot,
                (*vector::<WasmFunction, allocator<WasmFunction>>::index(
                    &raw const (*(*decoder).base.module).functions,
                    (*imm).base.index as usize,
                ))
                .code
                .length() as i32,
            ) {
                if V8_FLAGS.trace_wasm_inlining.to_bool() {
                    print_f(
                        c"[function %d%s: inlining direct tail call #%d to function %d]\n".as_ptr(),
                        rt::va!(
                            (*this).func_index,
                            if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::Regular) {
                                rt::EMPTY.as_ptr()
                            } else {
                                c" (inlined)".as_ptr()
                            },
                            (*this).feedback_slot,
                            (*imm).base.index
                        ),
                    );
                }
                Self::inline_wasm_call(
                    this,
                    decoder,
                    (*imm).base.index,
                    (*imm).sig,
                    0,
                    true,
                    args,
                    std::ptr::null_mut::<Value>(),
                );
            } else {
                Self::build_wasm_maybe_return_call(
                    this,
                    decoder,
                    (*imm).sig,
                    V::<CallTarget>::from_v::<Word64>(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::relocatable_constant::<
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            (*imm).base.index as isize,
                            RelocInfoMode::WASM_CALL,
                        ),
                    ),
                    V::<HeapObject>::from_v::<WasmTrustedInstanceData>(InstanceCache::trusted_instance_data(
                        (*this).instance_cache,
                    )),
                    args,
                    WasmCallKind::WasmFunction,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn call_indirect(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        index: *const Value,
        imm: *const CallIndirectImmediate,
        args: *const Value,
        returns: *mut Value,
    ) {
        if V8_FLAGS.wasm_inlining_call_indirect.to_bool() {
            check_3!(V8_FLAGS.wasm_inlining, c"v8_flags.wasm_inlining");
            (*this).feedback_slot = (*this).feedback_slot.wrapping_add(1);
            // In case of being unreachable, skip it because it tries to access nodes
            // which might be non-existent (OpIndex::invalid()) in unreachable code.
            if AssemblerDataViewLoweringReducerVariableReducer::generating_unreachable_operations(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                ),
            ) {
                return;
            }
            if Self::should_inline(this, decoder, (*this).feedback_slot, i32::MAX) {
                let index_wordptr = Self::table_address_to_uint_ptr_or_oob_trap(
                    this,
                    (*(*imm).table_imm.table).address_type,
                    (*index).get::<Word>(),
                );
                // Load the instance here even though it's only used below, in the hope
                // that load elimination can use it when fetching the target next.
                let instance = InstanceCache::trusted_instance_data((*this).instance_cache);
                // We are only interested in the target here for comparison against
                // the inlined call target below.
                // In particular, we don't need a dynamic type or null check: If the
                // actual call target (at runtime) is equal to the inlined call target,
                // we know already from the static check on the inlinee (see below) that
                // the inlined code has the right signature.
                let needs_type_or_null_check = false;
                let pair { first: target, second: implicit_arg } = Self::build_indirect_call_target_and_implicit_arg(
                    this,
                    decoder,
                    index_wordptr,
                    *imm,
                    needs_type_or_null_check,
                );
                let return_count = FunctionSig::return_count((*imm).sig);
                let feedback_cases = Self::get_feedback_cases(this, decoder);
                rt::scoped!(VectorOpIndex, case_returns = VectorOpIndex::with_n(return_count));
                // The slow path is the non-inlined generic `call_indirect`,
                // or a deopt node if that is enabled.
                let slowpath_case: i32 = 1;
                rt::object!(
                    SmallVector<*mut Block, 5>,
                    case_blocks = <SmallVector<*mut Block, 5>>::construct::<{ INLINE_SIZE_5 }>()
                );
                for _ in 0..feedback_cases.size().wrapping_add(slowpath_case as usize) {
                    <SmallVector<*mut Block, 5>>::push_back(
                        case_blocks,
                        AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                    );
                }
                // Block for the slowpath, i.e., the not-inlined call or deopt.
                let no_inline_block = *<SmallVector<*mut Block, 5>>::back_mut(case_blocks);
                // Block for merging results after the inlined code.
                let merge = AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                ));
                // Creating the frame state here allows us to share the frame state
                // between a deopt due to wrong instance and deopt due to wrong target.
                let frame_state = V::<EagerFrameState>::from_op_index(if Self::deopts_enabled(this) {
                    Self::create_frame_state(this, decoder, (*imm).sig, index, args).base
                } else {
                    OpIndex::invalid()
                });
                // create_frame_state may have disabled deopts.
                let mut use_deopt_slowpath = Self::deopts_enabled(this);
                if use_deopt_slowpath && Self::get_has_non_inlinable_targets(this, decoder) {
                    if V8_FLAGS.trace_wasm_inlining.to_bool() {
                        print_f(c"[function %d%s: Not emitting deopt slow-path for call_indirect #%d as feedback contains non-inlineable targets]\n".as_ptr(), rt::va!((*this).func_index, if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::Regular) { rt::EMPTY.as_ptr() } else { c" (inlined)".as_ptr() }, (*this).feedback_slot));
                    }
                    use_deopt_slowpath = false;
                }
                // Wasm functions are semantically closures over the instance, but
                // when we inline a target in the following, we implicitly assume the
                // inlinee instance is the same as the caller's instance.
                // Directly jump to the non-inlined slowpath if that's violated.
                // Note that for `call_ref` this isn't necessary, because the funcref
                // equality check already captures both code and instance equality.
                let unlikely_cross_instance_call = BranchHint::True;
                // Note that the `implicit_arg` can never be a `WasmImportData`,
                // since we don't inline imported functions right now.
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::branch::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            V::<MaybeObject>::from_v::<ExposedTrustedObject>(implicit_arg),
                            V::<MaybeObject>::from_v::<WasmTrustedInstanceData>(instance),
                        ),
                        unlikely_cross_instance_call,
                    ),
                    *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, 0),
                    no_inline_block,
                );
                for i in 0..feedback_cases.size() {
                    AssemblerDataViewLoweringReducerVariableReducer::bind(
                        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        ),
                        *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, i),
                    );
                    let tree = *feedback_cases.index(i);
                    if tree.is_null() || !InliningTree::is_inlined(tree) {
                        // Fall through to the next case.
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, i + 1),
                        );
                        // Do not use the deopt slowpath if we decided to not inline (at
                        // least) one call target.
                        // Otherwise, this could lead to a deopt loop.
                        use_deopt_slowpath = false;
                        continue;
                    }
                    let inlined_index = InliningTree::function_index(tree);
                    // Ensure that we only inline if the inlinee's signature is compatible
                    // with the call_indirect. In other words, perform the type check that
                    // would normally be done dynamically (see above
                    // `build_indirect_call_target_and_implicit_arg`) statically on the inlined
                    // target. This can fail, e.g., because the mapping of feedback back
                    // to function indices may produce spurious targets, or because the
                    // feedback in the JS heap has been corrupted by a vulnerability.
                    if !Self::inline_target_is_type_compatible(
                        this,
                        (*decoder).base.module,
                        (*imm).sig,
                        (*vector::<WasmFunction, allocator<WasmFunction>>::index(
                            &raw const (*(*decoder).base.module).functions,
                            inlined_index as usize,
                        ))
                        .sig,
                    ) {
                        if V8_FLAGS.trace_wasm_inlining.to_bool()
                            || (V8_FLAGS.trace_wasm_compilation_hints.to_bool()
                                && Self::inlining_targets_provided_by_custom_section(this))
                        {
                            print_f(
                                c"[function %d%s: Will not inline function %d: wrong signature.%s]\n".as_ptr(),
                                rt::va!(
                                    (*this).func_index,
                                    if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::Regular) {
                                        rt::EMPTY.as_ptr()
                                    } else {
                                        c" (inlined)".as_ptr()
                                    },
                                    inlined_index,
                                    if Self::inlining_targets_provided_by_custom_section(this) {
                                        c" Maybe a faulty compilation hint?".as_ptr()
                                    } else {
                                        rt::EMPTY.as_ptr()
                                    }
                                ),
                            );
                        }
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, i + 1),
                        );
                        // Do not use the deopt slowpath if we decided to not inline (at
                        // least) one call target.
                        // Otherwise, this could lead to a deopt loop.
                        use_deopt_slowpath = false;
                        continue;
                    }
                    let inlined_target = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::relocatable_wasm_indirect_call_target(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), inlined_index);
                    let is_last_feedback_case = i == feedback_cases.size().wrapping_sub(1);
                    if use_deopt_slowpath && is_last_feedback_case {
                        Self::deopt_if_not(
                            this,
                            decoder,
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                ConstOrV::<Word32, u32>::from_v(target),
                                ConstOrV::<Word32, u32>::from_v(inlined_target),
                            )
                            .base,
                            frame_state,
                        );
                    } else {
                        let inline_block =
                            AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            ));
                        let hint: BranchHint = if is_last_feedback_case { BranchHint::True } else { BranchHint::None };
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::branch::<
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConstOrV::<Word32, u32>::from_v(target),
                                    ConstOrV::<Word32, u32>::from_v(inlined_target),
                                ),
                                hint,
                            ),
                            inline_block,
                            *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, i + 1),
                        );
                        AssemblerDataViewLoweringReducerVariableReducer::bind(
                            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            ),
                            inline_block,
                        );
                    }
                    rt::local!(SmallZoneVector<Value, 4>, direct_returns = SmallZoneVector::<Value, 4>::construct::<{ INLINE_SIZE_4 }>((*decoder).base.zone));
                    SmallVectorZoneAllocator::<Value, 4>::resize_no_init(
                        direct_returns as *mut SmallVectorZoneAllocator<Value, 4>,
                        return_count,
                    );
                    if V8_FLAGS.trace_wasm_inlining.to_bool() {
                        print_f(
                            c"[function %d%s: Speculatively inlining call_indirect #%d, case #%zu, to function %d]\n"
                                .as_ptr(),
                            rt::va!(
                                (*this).func_index,
                                if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::Regular) {
                                    rt::EMPTY.as_ptr()
                                } else {
                                    c" (inlined)".as_ptr()
                                },
                                (*this).feedback_slot,
                                i,
                                inlined_index
                            ),
                        );
                    }
                    Self::inline_wasm_call(
                        this,
                        decoder,
                        inlined_index,
                        (*imm).sig,
                        i as u32,
                        false,
                        args,
                        SmallVectorZoneAllocator::<Value, 4>::data(
                            direct_returns as *mut SmallVectorZoneAllocator<Value, 4>,
                        ),
                    );
                    if !AssemblerDataViewLoweringReducerVariableReducer::current_block(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    ))
                    .is_null()
                    {
                        // Only add phi inputs and a Goto to {merge} if the current_block is
                        // not nullptr. If the current_block is nullptr, it means that the
                        // inlined body unconditionally exits early (likely an unconditional
                        // trap or throw).
                        let mut ret_: usize = 0;
                        while ret_
                            < SmallVectorZoneAllocator::<Value, 4>::size(
                                direct_returns as *const SmallVectorZoneAllocator<Value, 4>,
                            )
                        {
                            <SmallVector<OpIndex, 2>>::push_back(
                                VectorOpIndex::index_mut(&raw mut case_returns, ret_),
                                (*SmallVectorZoneAllocator::<Value, 4>::index_mut(
                                    direct_returns as *mut SmallVectorZoneAllocator<Value, 4>,
                                    ret_,
                                ))
                                .op
                                .base,
                            );
                            ret_ += 1;
                        }
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            merge,
                        );
                    }
                }
                AssemblerDataViewLoweringReducerVariableReducer::bind(
                    WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    ),
                    no_inline_block,
                );
                if use_deopt_slowpath {
                    // We need this unconditional deopt only for the "instance check",
                    // as the last "target check" already uses a `deopt_if_not` node.
                    Self::deopt(this, decoder, frame_state);
                } else {
                    let pair { first: call_target, second: call_implicit_arg } =
                        Self::build_indirect_call_target_and_implicit_arg(this, decoder, index_wordptr, *imm, true);
                    rt::local!(SmallZoneVector<Value, 4>, indirect_returns = SmallZoneVector::<Value, 4>::construct::<{ INLINE_SIZE_4 }>((*decoder).base.zone));
                    SmallVectorZoneAllocator::<Value, 4>::resize_no_init(
                        indirect_returns as *mut SmallVectorZoneAllocator<Value, 4>,
                        return_count,
                    );
                    Self::build_wasm_call(
                        this,
                        decoder,
                        (*imm).sig,
                        V::<CallTarget>::from_v::<Word32>(call_target),
                        V::<HeapObject>::from_v::<ExposedTrustedObject>(call_implicit_arg),
                        args,
                        SmallVectorZoneAllocator::<Value, 4>::data(
                            indirect_returns as *mut SmallVectorZoneAllocator<Value, 4>,
                        ),
                        WasmCallKind::WasmIndirectFunction,
                        CheckForException::CatchInThisFrame,
                    );
                    let mut ret_: usize = 0;
                    while ret_
                        < SmallVectorZoneAllocator::<Value, 4>::size(
                            indirect_returns as *const SmallVectorZoneAllocator<Value, 4>,
                        )
                    {
                        <SmallVector<OpIndex, 2>>::push_back(
                            VectorOpIndex::index_mut(&raw mut case_returns, ret_),
                            (*SmallVectorZoneAllocator::<Value, 4>::index_mut(
                                indirect_returns as *mut SmallVectorZoneAllocator<Value, 4>,
                                ret_,
                            ))
                            .op
                            .base,
                        );
                        ret_ += 1;
                    }
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        merge,
                    );
                }
                AssemblerDataViewLoweringReducerVariableReducer::bind(
                    WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    ),
                    merge,
                );
                let mut i: usize = 0;
                while i < VectorOpIndex::size(&raw const case_returns) {
                    (*returns.add(i)).op = V::<Any>::from_op_index(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::phi_op_index::<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            vector_of::<SmallVector<OpIndex, 2>, OpIndex>(VectorOpIndex::index_mut(
                                &raw mut case_returns,
                                i,
                            ))
                            .to_op_index_vector(),
                            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::representation_for(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                FunctionSig::get_return((*imm).sig, i).base,
                            ),
                        ),
                    );
                    i += 1;
                }
                return;
            } // should_inline
        } // v8_flags.wasm_inlining_call_indirect
        // Didn't inline.
        let index_wordptr = Self::table_address_to_uint_ptr_or_oob_trap(
            this,
            (*(*imm).table_imm.table).address_type,
            (*index).get::<Word>(),
        );
        let pair { first: target, second: implicit_arg } =
            Self::build_indirect_call_target_and_implicit_arg(this, decoder, index_wordptr, *imm, true);
        Self::build_wasm_call(
            this,
            decoder,
            (*imm).sig,
            V::<CallTarget>::from_v::<Word32>(target),
            V::<HeapObject>::from_v::<ExposedTrustedObject>(implicit_arg),
            args,
            returns,
            WasmCallKind::WasmIndirectFunction,
            CheckForException::CatchInThisFrame,
        );
    }

    #[inline]
    pub unsafe fn return_call_indirect(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        index: *const Value,
        imm: *const CallIndirectImmediate,
        args: *const Value,
    ) {
        if V8_FLAGS.wasm_inlining_call_indirect.to_bool() {
            check_3!(V8_FLAGS.wasm_inlining, c"v8_flags.wasm_inlining");
            (*this).feedback_slot = (*this).feedback_slot.wrapping_add(1);
            if Self::should_inline(this, decoder, (*this).feedback_slot, i32::MAX) {
                let index_wordptr = Self::table_address_to_uint_ptr_or_oob_trap(
                    this,
                    (*(*imm).table_imm.table).address_type,
                    (*index).get::<Word>(),
                );
                // Load the instance here even though it's only used below, in the hope
                // that load elimination can use it when fetching the target next.
                let instance = InstanceCache::trusted_instance_data((*this).instance_cache);
                // We are only interested in the target here for comparison against
                // the inlined call target below.
                // In particular, we don't need a dynamic type or null check: If the
                // actual call target (at runtime) is equal to the inlined call target,
                // we know already from the static check on the inlinee (see below) that
                // the inlined code has the right signature.
                let needs_type_or_null_check = false;
                let pair { first: target, second: implicit_arg } = Self::build_indirect_call_target_and_implicit_arg(
                    this,
                    decoder,
                    index_wordptr,
                    *imm,
                    needs_type_or_null_check,
                );
                let feedback_cases = Self::get_feedback_cases(this, decoder);
                let slowpath_case: i32 = 1;
                rt::object!(
                    SmallVector<*mut Block, 5>,
                    case_blocks = <SmallVector<*mut Block, 5>>::construct::<{ INLINE_SIZE_5 }>()
                );
                for _ in 0..feedback_cases.size().wrapping_add(slowpath_case as usize) {
                    <SmallVector<*mut Block, 5>>::push_back(
                        case_blocks,
                        AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                    );
                }
                // Block for the slowpath, i.e., the not-inlined call.
                let no_inline_block = *<SmallVector<*mut Block, 5>>::back_mut(case_blocks);
                // Wasm functions are semantically closures over the instance, but
                // when we inline a target in the following, we implicitly assume the
                // inlinee instance is the same as the caller's instance.
                // Directly jump to the non-inlined slowpath if that's violated.
                // Note that for `call_ref` this isn't necessary, because the funcref
                // equality check already captures both code and instance equality.
                let unlikely_cross_instance_call = BranchHint::True;
                // Note that the `implicit_arg` can never be a `WasmImportData`,
                // since we don't inline imported functions right now.
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::branch::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            V::<MaybeObject>::from_v::<ExposedTrustedObject>(implicit_arg),
                            V::<MaybeObject>::from_v::<WasmTrustedInstanceData>(instance),
                        ),
                        unlikely_cross_instance_call,
                    ),
                    *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, 0),
                    no_inline_block,
                );
                for i in 0..feedback_cases.size() {
                    AssemblerDataViewLoweringReducerVariableReducer::bind(
                        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        ),
                        *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, i),
                    );
                    let tree = *feedback_cases.index(i);
                    if tree.is_null() || !InliningTree::is_inlined(tree) {
                        // Fall through to the next case.
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, i + 1),
                        );
                        continue;
                    }
                    let inlined_index = InliningTree::function_index(tree);
                    // Ensure that we only inline if the inlinee's signature is compatible
                    // with the call_indirect. In other words, perform the type check that
                    // would normally be done dynamically (see above
                    // `build_indirect_call_target_and_implicit_arg`) statically on the inlined
                    // target. This can fail, e.g., because the mapping of feedback back
                    // to function indices may produce spurious targets, or because the
                    // feedback in the JS heap has been corrupted by a vulnerability.
                    if !Self::inline_target_is_type_compatible(
                        this,
                        (*decoder).base.module,
                        (*imm).sig,
                        (*vector::<WasmFunction, allocator<WasmFunction>>::index(
                            &raw const (*(*decoder).base.module).functions,
                            inlined_index as usize,
                        ))
                        .sig,
                    ) {
                        if V8_FLAGS.trace_wasm_inlining.to_bool()
                            || (V8_FLAGS.trace_wasm_compilation_hints.to_bool()
                                && Self::inlining_targets_provided_by_custom_section(this))
                        {
                            print_f(
                                c"[function %d%s: Will not inline function %d: wrong signature.%s]\n".as_ptr(),
                                rt::va!(
                                    (*this).func_index,
                                    if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::Regular) {
                                        rt::EMPTY.as_ptr()
                                    } else {
                                        c" (inlined)".as_ptr()
                                    },
                                    inlined_index,
                                    if Self::inlining_targets_provided_by_custom_section(this) {
                                        c" Maybe a faulty compilation hint?".as_ptr()
                                    } else {
                                        rt::EMPTY.as_ptr()
                                    }
                                ),
                            );
                        }
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, i + 1),
                        );
                        continue;
                    }
                    let inlined_target = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::relocatable_wasm_indirect_call_target(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), inlined_index);
                    let inline_block =
                        AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        ));
                    let is_last_case = i == feedback_cases.size().wrapping_sub(1);
                    let hint: BranchHint = if is_last_case { BranchHint::True } else { BranchHint::None };
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::branch::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                ConstOrV::<Word32, u32>::from_v(target),
                                ConstOrV::<Word32, u32>::from_v(inlined_target),
                            ),
                            hint,
                        ),
                        inline_block,
                        *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, i + 1),
                    );
                    AssemblerDataViewLoweringReducerVariableReducer::bind(
                        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        ),
                        inline_block,
                    );
                    if V8_FLAGS.trace_wasm_inlining.to_bool() {
                        print_f(c"[function %d%s: Speculatively inlining return_call_indirect #%d, case #%zu, to function %d]\n".as_ptr(), rt::va!((*this).func_index, if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::Regular) { rt::EMPTY.as_ptr() } else { c" (inlined)".as_ptr() }, (*this).feedback_slot, i, inlined_index));
                    }
                    Self::inline_wasm_call(
                        this,
                        decoder,
                        inlined_index,
                        (*imm).sig,
                        i as u32,
                        true,
                        args,
                        std::ptr::null_mut::<Value>(),
                    );
                    // An inlined tail call should still terminate execution.
                }
                AssemblerDataViewLoweringReducerVariableReducer::bind(
                    WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    ),
                    no_inline_block,
                );
            } // should_inline
        } // v8_flags.wasm_inlining_call_indirect
        // Didn't inline.
        let index_wordptr = Self::table_address_to_uint_ptr_or_oob_trap(
            this,
            (*(*imm).table_imm.table).address_type,
            (*index).get::<Word>(),
        );
        let pair { first: target, second: implicit_arg } =
            Self::build_indirect_call_target_and_implicit_arg(this, decoder, index_wordptr, *imm, true);
        Self::build_wasm_maybe_return_call(
            this,
            decoder,
            (*imm).sig,
            V::<CallTarget>::from_v::<Word32>(target),
            V::<HeapObject>::from_v::<ExposedTrustedObject>(implicit_arg),
            args,
            WasmCallKind::WasmIndirectFunction,
        );
    }

    #[inline]
    pub unsafe fn call_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        func_ref: *const Value,
        sig: *const FunctionSig,
        args: *const Value,
        returns: *mut Value,
    ) {
        // TODO(14108): As the slot needs to be aligned with Liftoff, ideally the
        // stack slot index would be provided by the decoder and passed to both
        // Liftoff and Turbofan.
        (*this).feedback_slot = (*this).feedback_slot.wrapping_add(1);
        // In case of being unreachable, skip it because it tries to access nodes
        // which might be non-existent (OpIndex::invalid()) in unreachable code.
        if AssemblerDataViewLoweringReducerVariableReducer::generating_unreachable_operations(WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerVariableReducer,
        >::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
        )) {
            return;
        }
        if Self::should_inline(this, decoder, (*this).feedback_slot, i32::MAX) {
            let func_refs =
                V::<FixedArray>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    InstanceCache::trusted_instance_data((*this).instance_cache).base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    WasmTrustedInstanceData::FUNC_REFS_OFFSET as i32,
                ));
            let return_count = FunctionSig::return_count(sig);
            let feedback_cases = Self::get_feedback_cases(this, decoder);
            rt::scoped!(VectorOpIndex, case_returns = VectorOpIndex::with_n(return_count));
            // The slow path is the non-inlined generic `call_ref`,
            // or a deopt node if that is enabled.
            let slowpath_case: i32 = 1;
            rt::object!(
                SmallVector<*mut Block, 5>,
                case_blocks = <SmallVector<*mut Block, 5>>::construct::<{ INLINE_SIZE_5 }>()
            );
            for _ in 0..feedback_cases.size().wrapping_add(slowpath_case as usize) {
                <SmallVector<*mut Block, 5>>::push_back(
                    case_blocks,
                    AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                );
            }
            let merge = AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            ));
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, 0),
            );
            let mut use_deopt_slowpath = Self::deopts_enabled(this);
            for i in 0..feedback_cases.size() {
                AssemblerDataViewLoweringReducerVariableReducer::bind(
                    WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    ),
                    *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, i),
                );
                let tree = *feedback_cases.index(i);
                if tree.is_null() || !InliningTree::is_inlined(tree) {
                    // Fall through to the next case.
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, i + 1),
                    );
                    // Do not use the deopt slowpath if we decided to not inline (at
                    // least) one call target. Otherwise, this could lead to a deopt loop.
                    use_deopt_slowpath = false;
                    continue;
                }
                let inlined_index = InliningTree::function_index(tree);
                if Self::inlining_targets_provided_by_custom_section(this) {
                    let inlinee = vector::<WasmFunction, allocator<WasmFunction>>::index(
                        &raw const (*(*decoder).base.module).functions,
                        inlined_index as usize,
                    );
                    if !Self::inline_target_is_type_compatible(this, (*decoder).base.module, sig, (*inlinee).sig) {
                        if V8_FLAGS.trace_wasm_inlining.to_bool() || V8_FLAGS.trace_wasm_compilation_hints.to_bool() {
                            print_f(
                                c"[function %d%s: Ignoring inlining hint to function %d: wrong signature]\n".as_ptr(),
                                rt::va!(
                                    (*this).func_index,
                                    if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::Regular) {
                                        rt::EMPTY.as_ptr()
                                    } else {
                                        c" (inlined)".as_ptr()
                                    },
                                    inlined_index
                                ),
                            );
                        }
                        // Fall through to the next case.
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, i + 1),
                        );
                        // Do not use the deopt slowpath if we decided to not inline (at
                        // least) one call target. Otherwise, this could lead to a deopt
                        // loop.
                        use_deopt_slowpath = false;
                        continue;
                    }
                }
                let inlined_func_ref =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_fixed_array_element(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        func_refs,
                        inlined_index as i32,
                    );
                let is_last_feedback_case = i == feedback_cases.size().wrapping_sub(1);
                if use_deopt_slowpath && is_last_feedback_case {
                    if Self::get_has_non_inlinable_targets(this, decoder) {
                        if V8_FLAGS.trace_wasm_inlining.to_bool() {
                            print_f(c"[function %d%s: Not emitting deopt slow-path for call_ref #%d as feedback contains non-inlineable targets]\n".as_ptr(), rt::va!((*this).func_index, if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::Regular) { rt::EMPTY.as_ptr() } else { c" (inlined)".as_ptr() }, (*this).feedback_slot));
                        }
                        use_deopt_slowpath = false;
                    }
                }
                let mut emit_deopt = use_deopt_slowpath && is_last_feedback_case;
                if emit_deopt {
                    let frame_state = Self::create_frame_state(this, decoder, sig, func_ref, args);
                    if frame_state.base.valid() {
                        Self::deopt_if_not(
                            this,
                            decoder,
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tagged_equal(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                (*func_ref).get::<MaybeObject>(),
                                V::<MaybeObject>::from_v::<Object>(inlined_func_ref),
                            )
                            .base,
                            frame_state,
                        );
                    } else {
                        emit_deopt = false;
                        use_deopt_slowpath = false;
                    }
                }
                if !emit_deopt {
                    let inline_block =
                        AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        ));
                    let hint: BranchHint = if is_last_feedback_case { BranchHint::True } else { BranchHint::None };
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::branch::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tagged_equal(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                (*func_ref).get::<MaybeObject>(),
                                V::<MaybeObject>::from_v::<Object>(inlined_func_ref),
                            ),
                            hint,
                        ),
                        inline_block,
                        *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, i + 1),
                    );
                    AssemblerDataViewLoweringReducerVariableReducer::bind(
                        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        ),
                        inline_block,
                    );
                }
                rt::local!(SmallZoneVector<Value, 4>, direct_returns = SmallZoneVector::<Value, 4>::construct::<{ INLINE_SIZE_4 }>((*decoder).base.zone));
                SmallVectorZoneAllocator::<Value, 4>::resize_no_init(
                    direct_returns as *mut SmallVectorZoneAllocator<Value, 4>,
                    return_count,
                );
                if V8_FLAGS.trace_wasm_inlining.to_bool() {
                    print_f(
                        c"[function %d%s: Speculatively inlining call_ref #%d, case #%zu, to function %d]\n".as_ptr(),
                        rt::va!(
                            (*this).func_index,
                            if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::Regular) {
                                rt::EMPTY.as_ptr()
                            } else {
                                c" (inlined)".as_ptr()
                            },
                            (*this).feedback_slot,
                            i,
                            inlined_index
                        ),
                    );
                }
                Self::inline_wasm_call(
                    this,
                    decoder,
                    inlined_index,
                    sig,
                    i as u32,
                    false,
                    args,
                    SmallVectorZoneAllocator::<Value, 4>::data(
                        direct_returns as *mut SmallVectorZoneAllocator<Value, 4>,
                    ),
                );
                // inline_wasm_call might have called disable_deopts().
                use_deopt_slowpath = use_deopt_slowpath && Self::deopts_enabled(this);
                if !AssemblerDataViewLoweringReducerVariableReducer::current_block(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                ))
                .is_null()
                {
                    // Only add phi inputs and a Goto to {merge} if the current_block is
                    // not nullptr. If the current_block is nullptr, it means that the
                    // inlined body unconditionally exits early (likely an unconditional
                    // trap or throw).
                    let mut ret_: usize = 0;
                    while ret_
                        < SmallVectorZoneAllocator::<Value, 4>::size(
                            direct_returns as *const SmallVectorZoneAllocator<Value, 4>,
                        )
                    {
                        <SmallVector<OpIndex, 2>>::push_back(
                            VectorOpIndex::index_mut(&raw mut case_returns, ret_),
                            (*SmallVectorZoneAllocator::<Value, 4>::index_mut(
                                direct_returns as *mut SmallVectorZoneAllocator<Value, 4>,
                                ret_,
                            ))
                            .op
                            .base,
                        );
                        ret_ += 1;
                    }
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        merge,
                    );
                }
            }
            if !use_deopt_slowpath {
                let no_inline_block = *<SmallVector<*mut Block, 5>>::back_mut(case_blocks);
                AssemblerDataViewLoweringReducerVariableReducer::bind(
                    WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    ),
                    no_inline_block,
                );
                let pair { first: target, second: implicit_arg } =
                    Self::build_function_reference_target_and_implicit_arg(
                        this,
                        (*func_ref).get::<WasmFuncRef>(),
                        (*func_ref).base.type_,
                    );
                rt::local!(SmallZoneVector<Value, 4>, ref_returns = SmallZoneVector::<Value, 4>::construct::<{ INLINE_SIZE_4 }>((*decoder).base.zone));
                SmallVectorZoneAllocator::<Value, 4>::resize_no_init(
                    ref_returns as *mut SmallVectorZoneAllocator<Value, 4>,
                    return_count,
                );
                Self::build_wasm_call(
                    this,
                    decoder,
                    sig,
                    V::<CallTarget>::from_v::<Word32>(target),
                    V::<HeapObject>::from_v::<ExposedTrustedObject>(implicit_arg),
                    args,
                    SmallVectorZoneAllocator::<Value, 4>::data(ref_returns as *mut SmallVectorZoneAllocator<Value, 4>),
                    WasmCallKind::WasmIndirectFunction,
                    CheckForException::CatchInThisFrame,
                );
                let mut ret_: usize = 0;
                while ret_
                    < SmallVectorZoneAllocator::<Value, 4>::size(
                        ref_returns as *const SmallVectorZoneAllocator<Value, 4>,
                    )
                {
                    <SmallVector<OpIndex, 2>>::push_back(
                        VectorOpIndex::index_mut(&raw mut case_returns, ret_),
                        (*SmallVectorZoneAllocator::<Value, 4>::index_mut(
                            ref_returns as *mut SmallVectorZoneAllocator<Value, 4>,
                            ret_,
                        ))
                        .op
                        .base,
                    );
                    ret_ += 1;
                }
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    merge,
                );
            }
            AssemblerDataViewLoweringReducerVariableReducer::bind(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                ),
                merge,
            );
            let mut i: usize = 0;
            while i < VectorOpIndex::size(&raw const case_returns) {
                (*returns.add(i)).op = V::<Any>::from_op_index(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::phi_op_index::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        vector_of::<SmallVector<OpIndex, 2>, OpIndex>(VectorOpIndex::index_mut(
                            &raw mut case_returns,
                            i,
                        ))
                        .to_op_index_vector(),
                        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::representation_for(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            FunctionSig::get_return(sig, i).base,
                        ),
                    ),
                );
                i += 1;
            }
        } else {
            let pair { first: target, second: implicit_arg } = Self::build_function_reference_target_and_implicit_arg(
                this,
                (*func_ref).get::<WasmFuncRef>(),
                (*func_ref).base.type_,
            );
            Self::build_wasm_call(
                this,
                decoder,
                sig,
                V::<CallTarget>::from_v::<Word32>(target),
                V::<HeapObject>::from_v::<ExposedTrustedObject>(implicit_arg),
                args,
                returns,
                WasmCallKind::WasmIndirectFunction,
                CheckForException::CatchInThisFrame,
            );
        }
    }

    #[inline]
    pub unsafe fn return_call_ref(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        func_ref: *const Value,
        sig: *const FunctionSig,
        args: *const Value,
    ) {
        (*this).feedback_slot = (*this).feedback_slot.wrapping_add(1);
        if Self::should_inline(this, decoder, (*this).feedback_slot, i32::MAX) {
            let func_refs =
                V::<FixedArray>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    InstanceCache::trusted_instance_data((*this).instance_cache).base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    WasmTrustedInstanceData::FUNC_REFS_OFFSET as i32,
                ));
            let feedback_cases = Self::get_feedback_cases(this, decoder);
            let slowpath_case: i32 = 1;
            rt::object!(
                SmallVector<*mut Block, 5>,
                case_blocks = <SmallVector<*mut Block, 5>>::construct::<{ INLINE_SIZE_5 }>()
            );
            for _ in 0..feedback_cases.size().wrapping_add(slowpath_case as usize) {
                <SmallVector<*mut Block, 5>>::push_back(
                    case_blocks,
                    AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                );
            }
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, 0),
            );
            for i in 0..feedback_cases.size() {
                AssemblerDataViewLoweringReducerVariableReducer::bind(
                    WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    ),
                    *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, i),
                );
                let tree = *feedback_cases.index(i);
                if tree.is_null() || !InliningTree::is_inlined(tree) {
                    // Fall through to the next case.
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, i + 1),
                    );
                    continue;
                }
                let inlined_index = InliningTree::function_index(tree);
                if Self::inlining_targets_provided_by_custom_section(this) {
                    let inlinee = vector::<WasmFunction, allocator<WasmFunction>>::index(
                        &raw const (*(*decoder).base.module).functions,
                        inlined_index as usize,
                    );
                    if !Self::inline_target_is_type_compatible(this, (*decoder).base.module, sig, (*inlinee).sig) {
                        if V8_FLAGS.trace_wasm_inlining.to_bool() || V8_FLAGS.trace_wasm_compilation_hints.to_bool() {
                            print_f(
                                c"[function %d%s: Ignoring inlining hint to function %d: wrong signature]\n".as_ptr(),
                                rt::va!(
                                    (*this).func_index,
                                    if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::Regular) {
                                        rt::EMPTY.as_ptr()
                                    } else {
                                        c" (inlined)".as_ptr()
                                    },
                                    inlined_index
                                ),
                            );
                        }
                        // Fall through to the next case.
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, i + 1),
                        );
                        continue;
                    }
                }
                let inlined_func_ref =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_fixed_array_element(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        func_refs,
                        inlined_index as i32,
                    );
                let inline_block = AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                ));
                let is_last_case = i == feedback_cases.size().wrapping_sub(1);
                let hint: BranchHint = if is_last_case { BranchHint::True } else { BranchHint::None };
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::branch::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            (*func_ref).get::<MaybeObject>(),
                            V::<MaybeObject>::from_v::<Object>(inlined_func_ref),
                        ),
                        hint,
                    ),
                    inline_block,
                    *<SmallVector<*mut Block, 5>>::index_mut(case_blocks, i + 1),
                );
                AssemblerDataViewLoweringReducerVariableReducer::bind(
                    WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    ),
                    inline_block,
                );
                if V8_FLAGS.trace_wasm_inlining.to_bool() {
                    print_f(
                        c"[function %d%s: Speculatively inlining return_call_ref #%d, case #%zu, to function %d]\n"
                            .as_ptr(),
                        rt::va!(
                            (*this).func_index,
                            if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::Regular) {
                                rt::EMPTY.as_ptr()
                            } else {
                                c" (inlined)".as_ptr()
                            },
                            (*this).feedback_slot,
                            i,
                            inlined_index
                        ),
                    );
                }
                Self::inline_wasm_call(
                    this,
                    decoder,
                    inlined_index,
                    sig,
                    i as u32,
                    true,
                    args,
                    std::ptr::null_mut::<Value>(),
                );
                // An inlined tail call should still terminate execution.
            }
            let no_inline_block = *<SmallVector<*mut Block, 5>>::back_mut(case_blocks);
            AssemblerDataViewLoweringReducerVariableReducer::bind(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                ),
                no_inline_block,
            );
        }
        let pair { first: target, second: implicit_arg } = Self::build_function_reference_target_and_implicit_arg(
            this,
            (*func_ref).get::<WasmFuncRef>(),
            (*func_ref).base.type_,
        );
        Self::build_wasm_maybe_return_call(
            this,
            decoder,
            sig,
            V::<CallTarget>::from_v::<Word32>(target),
            V::<HeapObject>::from_v::<ExposedTrustedObject>(implicit_arg),
            args,
            WasmCallKind::WasmIndirectFunction,
        );
    }

    #[inline]
    pub unsafe fn catch_exception(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        imm: *const TagIndexImmediate,
        block: *mut Control,
        values: Vector<Value>,
    ) {
        if Self::deopts_enabled(this) {
            if V8_FLAGS.trace_wasm_inlining.to_bool() {
                print_f(c"[function %d%s: Disabling deoptimizations for speculative inlining due to legacy exception handling usage]\n".as_ptr(), rt::va!((*this).func_index, if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::Regular) { rt::EMPTY.as_ptr() } else { c" (inlined)".as_ptr() }));
            }
            Self::disable_deopts(this);
        }
        Self::bind_block_and_generate_phis(
            this,
            decoder,
            (*block).false_or_loop_or_catch_block,
            std::ptr::null_mut::<Merge<Value>>(),
            &raw mut (*block).exception as *mut OpIndex,
        );
        let tag_symbol = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::root_constant::<
            Symbol,
            { RootIndex::KwasmExceptionTagSymbol as u16 },
        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerVariableReducer,
        >::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
        )));
        let caught_tag =
            V::<WasmExceptionTag>::cast::<Object>(Self::call_builtin_through_jumptable_wasm_get_own_property(
                this,
                decoder,
                initializer_list::of(&[(*block).exception.base, tag_symbol.base]),
                CheckForException::No,
            ));
        // TODO(14616): Support shared tags.
        let instance_tags = load_immutable_protected_instance_field!(
            this,
            V::<Object>::from_v::<WasmTrustedInstanceData>(InstanceCache::trusted_instance_data(
                (*this).instance_cache
            ))
        );
        let expected_tag = V::<WasmExceptionTag>::cast::<Object>(
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_trusted_fixed_array_element(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                instance_tags,
                (*imm).base.index as i32,
            ),
        );
        let if_no_catch = Self::new_block_with_phis(this, decoder, std::ptr::null_mut::<Merge<Value>>());
        Self::setup_control_flow_edge(
            this,
            decoder,
            if_no_catch,
            0,
            V::<Object>::from_op_index(OpIndex::invalid()),
            std::ptr::null_mut::<Merge<Value>>(),
        );
        // If the tags don't match we continue with the next tag by setting the
        // no-catch environment as the new {block->false_or_loop_or_catch_block}
        // here.
        (*block).false_or_loop_or_catch_block = if_no_catch;
        if FunctionSig::parameter_count((*(*imm).tag).sig) == 1
            && FunctionSig::get_param((*(*imm).tag).sig, 0).base.is_reference_to(generic_kind::EXTERN)
        {
            // Check for the special case where the tag is WebAssembly.JSTag and the
            // exception is not a WebAssembly.Exception. In this case the exception is
            // caught and pushed on the operand stack.
            // Only perform this check if the tag signature is the same as
            // the JSTag signature, i.e. a single externref or (ref extern), otherwise
            // we know statically that it cannot be the JSTag.
            let caught_tag_undefined = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_root_constant(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                V::<Object>::from_v::<WasmExceptionTag>(caught_tag),
                RootIndex::UndefinedValue,
            );
            rt::object!(
                Label<LabelBase<false, Object>>,
                if_catch = Label::<LabelBase<false, Object>>::construct_assembler::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                    SelectLoweringReducer<
                        DataViewLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >,
                        >,
                    >,
                >(
                    (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                )
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                no_catch_merge = Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                    SelectLoweringReducer<
                        DataViewLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >,
                        >,
                    >,
                >(
                    (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                )
            );
            {
                let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConditionWithHint::new(caught_tag_undefined, BranchHint::False),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        let tag_object = V::<Object>::from_op_index(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                InstanceCache::native_context((*this).instance_cache).base,
                                LoadOpKind::tagged_base(),
                                MemoryRepresentation::tagged_pointer(),
                                Context::offset_of_element_at(ContextField::WASM_JS_TAG_INDEX as i32),
                            ),
                        );
                        let js_tag = V::<Object>::from_op_index(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                tag_object.base,
                                LoadOpKind::tagged_base(),
                                MemoryRepresentation::tagged_pointer(),
                                offset_of!(WasmTagObject, tag) as i32,
                            ),
                        );
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto_if::<
                            LabelBase<false, Object>,
                            *const TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            (),
                            List1ReducerBase,
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tagged_equal(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    V::<MaybeObject>::from_v::<WasmExceptionTag>(expected_tag),
                                    V::<MaybeObject>::from_v::<Object>(js_tag),
                                ),
                                BranchHint::None,
                            ),
                            if_catch,
                            &TupleV::<V<Object>>::from_u((*block).exception),
                        );
                        goto!(this, no_catch_merge);
                    } else if iteration == 1 && {
                        bound =
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                    {
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), V::<MaybeObject>::from_v::<WasmExceptionTag>(caught_tag), V::<MaybeObject>::from_v::<WasmExceptionTag>(expected_tag)), BranchHint::None), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    Self::unpack_wasm_exception(this, decoder, (*block).exception, values);
                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto::<LabelBase<false, Object>, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), List1ReducerBase>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), if_catch, &TupleV::<V<Object>>::from_u((*values.index(0)).get::<Object>()));
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                        goto!(this, no_catch_merge);
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                no_catch_merge,
                SourceLocation::current_if_debug(),
            )
            .parts();
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                if_no_catch,
            );
            let caught_exception =
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                    LabelBase<false, Object>,
                    TupleBoolV<V<Object>>,
                    List1ReducerBase,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    if_catch,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .1;
            // The first unpacked value is the exception itself in the case of a JS
            // exception.
            (*values.index(0)).op = V::<Any>::from_v::<Object>(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                    Object,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    caught_exception,
                    (*(values.index(0) as *mut ValueBaseNoValidationTag)).type_,
                ),
            );
        } else {
            let if_catch = AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            ));
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::branch::<
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        V::<MaybeObject>::from_v::<WasmExceptionTag>(caught_tag),
                        V::<MaybeObject>::from_v::<WasmExceptionTag>(expected_tag),
                    ),
                    BranchHint::None,
                ),
                if_catch,
                if_no_catch,
            );
            AssemblerDataViewLoweringReducerVariableReducer::bind(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                ),
                if_catch,
            );
            Self::unpack_wasm_exception(this, decoder, (*block).exception, values);
        }
    }

    #[inline]
    pub unsafe fn delegate(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        depth: u32,
        block: *mut Control,
    ) {
        Self::bind_block_and_generate_phis(
            this,
            decoder,
            (*block).false_or_loop_or_catch_block,
            std::ptr::null_mut::<Merge<Value>>(),
            &raw mut (*block).exception as *mut OpIndex,
        );
        if depth == WasmFullDecoderTurboshaftGraphBuildingInterface::control_depth(decoder).wrapping_sub(1) {
            if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::InlinedWithCatch) {
                if (*block).exception.base.valid() {
                    BlockPhis::add_incoming_exception((*this).return_phis, (*block).exception.base);
                }
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    (*this).return_catch_block,
                );
            } else {
                // We just throw to the caller, no need to handle the exception in this
                // frame.
                Self::call_builtin_through_jumptable_wasm_rethrow(
                    this,
                    decoder,
                    initializer_list::of(&[(*block).exception.base]),
                    CheckForException::No,
                );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::unreachable::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                    (),
                >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )));
            }
        } else {
            let target_catch = (*WasmFullDecoderTurboshaftGraphBuildingInterface::control_at(decoder, depth))
                .false_or_loop_or_catch_block;
            Self::setup_control_flow_edge(
                this,
                decoder,
                target_catch,
                0,
                (*block).exception,
                std::ptr::null_mut::<Merge<Value>>(),
            );
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                target_catch,
            );
        }
    }

    #[inline]
    pub unsafe fn catch_case(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        block: *mut Control,
        catch_case: *const CatchCase,
        values: Vector<Value>,
    ) {
        // If this is the first catch case, {block->false_or_loop_or_catch_block} is
        // the block that was created on block entry, and is where all throwing
        // instructions in the try-table jump to if they throw.
        // Otherwise, {block->false_or_loop_or_catch_block} has been overwritten by
        // the previous handler, and is where we jump to if we did not catch the
        // exception yet.
        Self::bind_block_and_generate_phis(
            this,
            decoder,
            (*block).false_or_loop_or_catch_block,
            std::ptr::null_mut::<Merge<Value>>(),
            &raw mut (*block).exception as *mut OpIndex,
        );
        if (*catch_case).kind == CATCH_ALL || (*catch_case).kind == CATCH_ALL_REF {
            if (*catch_case).kind == CATCH_ALL_REF {
                (*values.back()).op = V::<Any>::from_v::<Object>(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                        Object,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        (*block).exception,
                        (*(values.back() as *mut ValueBaseNoValidationTag)).type_,
                    ),
                );
            }
            Self::br_or_ret(this, decoder, (*catch_case).br_imm.depth, 0);
            return;
        }
        let tag_symbol = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::root_constant::<
            Symbol,
            { RootIndex::KwasmExceptionTagSymbol as u16 },
        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerVariableReducer,
        >::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
        )));
        let caught_tag =
            V::<WasmExceptionTag>::cast::<Object>(Self::call_builtin_through_jumptable_wasm_get_own_property(
                this,
                decoder,
                initializer_list::of(&[(*block).exception.base, tag_symbol.base]),
                CheckForException::No,
            ));
        // TODO(14616): Support shared tags.
        let instance_tags = load_immutable_protected_instance_field!(
            this,
            V::<Object>::from_v::<WasmTrustedInstanceData>(InstanceCache::trusted_instance_data(
                (*this).instance_cache
            ))
        );
        let expected_tag = V::<WasmExceptionTag>::cast::<Object>(
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_trusted_fixed_array_element(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                instance_tags,
                (*catch_case).maybe_tag.tag_imm.base.index as i32,
            ),
        );
        let if_no_catch = Self::new_block_with_phis(this, decoder, std::ptr::null_mut::<Merge<Value>>());
        Self::setup_control_flow_edge(
            this,
            decoder,
            if_no_catch,
            0,
            V::<Object>::from_op_index(OpIndex::invalid()),
            std::ptr::null_mut::<Merge<Value>>(),
        );
        // If the tags don't match we continue with the next tag by setting the
        // no-catch environment as the new {block->false_or_loop_or_catch_block}
        // here.
        (*block).false_or_loop_or_catch_block = if_no_catch;
        if FunctionSig::parameter_count((*(*catch_case).maybe_tag.tag_imm.tag).sig) == 1
            && WASM_EXTERN_REF.base.eq(FunctionSig::get_param((*(*catch_case).maybe_tag.tag_imm.tag).sig, 0))
        {
            // Check for the special case where the tag is WebAssembly.JSTag and the
            // exception is not a WebAssembly.Exception. In this case the exception is
            // caught and pushed on the operand stack.
            // Only perform this check if the tag signature is the same as
            // the JSTag signature, i.e. a single externref, otherwise
            // we know statically that it cannot be the JSTag.
            let caught_tag_undefined = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_root_constant(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                V::<Object>::from_v::<WasmExceptionTag>(caught_tag),
                RootIndex::UndefinedValue,
            );
            rt::object!(
                Label<LabelBase<false, Object>>,
                if_catch = Label::<LabelBase<false, Object>>::construct_assembler::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                    SelectLoweringReducer<
                        DataViewLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >,
                        >,
                    >,
                >(
                    (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                )
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                no_catch_merge = Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                    SelectLoweringReducer<
                        DataViewLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >,
                        >,
                    >,
                >(
                    (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                )
            );
            {
                let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConditionWithHint::new(caught_tag_undefined, BranchHint::False),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        let tag_object = V::<Object>::from_op_index(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                InstanceCache::native_context((*this).instance_cache).base,
                                LoadOpKind::tagged_base(),
                                MemoryRepresentation::tagged_pointer(),
                                Context::offset_of_element_at(ContextField::WASM_JS_TAG_INDEX as i32),
                            ),
                        );
                        let js_tag = V::<Object>::from_op_index(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                tag_object.base,
                                LoadOpKind::tagged_base(),
                                MemoryRepresentation::tagged_pointer(),
                                offset_of!(WasmTagObject, tag) as i32,
                            ),
                        );
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto_if::<
                            LabelBase<false, Object>,
                            *const TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            (),
                            List1ReducerBase,
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tagged_equal(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    V::<MaybeObject>::from_v::<WasmExceptionTag>(expected_tag),
                                    V::<MaybeObject>::from_v::<Object>(js_tag),
                                ),
                                BranchHint::None,
                            ),
                            if_catch,
                            &TupleV::<V<Object>>::from_u((*block).exception),
                        );
                        goto!(this, no_catch_merge);
                    } else if iteration == 1 && {
                        bound =
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                    {
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), V::<MaybeObject>::from_v::<WasmExceptionTag>(caught_tag), V::<MaybeObject>::from_v::<WasmExceptionTag>(expected_tag)), BranchHint::None), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    if (*catch_case).kind == CATCH_REF {
                                        Self::unpack_wasm_exception(
                                            this,
                                            decoder,
                                            (*block).exception,
                                            values.sub_vector(0, values.size().wrapping_sub(1)),
                                        );
                                    } else {
                                        Self::unpack_wasm_exception(this, decoder, (*block).exception, values);
                                    }
                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto::<LabelBase<false, Object>, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), List1ReducerBase>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), if_catch, &TupleV::<V<Object>>::from_u((*values.index(0)).get::<Object>()));
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                        goto!(this, no_catch_merge);
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                no_catch_merge,
                SourceLocation::current_if_debug(),
            )
            .parts();
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                if_no_catch,
            );
            let caught_exception =
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                    LabelBase<false, Object>,
                    TupleBoolV<V<Object>>,
                    List1ReducerBase,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    if_catch,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .1;
            // The first unpacked value is the exception itself in the case of a JS
            // exception.
            (*values.index(0)).op = V::<Any>::from_v::<Object>(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                    Object,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    caught_exception,
                    (*(values.index(0) as *mut ValueBaseNoValidationTag)).type_,
                ),
            );
            if (*catch_case).kind == CATCH_REF {
                (*values.back()).op = V::<Any>::from_v::<Object>(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                        Object,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        (*block).exception,
                        (*(values.back() as *mut ValueBaseNoValidationTag)).type_,
                    ),
                );
            }
        } else {
            let if_catch = AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            ));
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::branch::<
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        V::<MaybeObject>::from_v::<WasmExceptionTag>(caught_tag),
                        V::<MaybeObject>::from_v::<WasmExceptionTag>(expected_tag),
                    ),
                    BranchHint::None,
                ),
                if_catch,
                if_no_catch,
            );
            AssemblerDataViewLoweringReducerVariableReducer::bind(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                ),
                if_catch,
            );
            if (*catch_case).kind == CATCH_REF {
                Self::unpack_wasm_exception(
                    this,
                    decoder,
                    (*block).exception,
                    values.sub_vector(0, values.size().wrapping_sub(1)),
                );
                (*values.back()).op = V::<Any>::from_v::<Object>(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                        Object,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        (*block).exception,
                        (*(values.back() as *mut ValueBaseNoValidationTag)).type_,
                    ),
                );
            } else {
                Self::unpack_wasm_exception(this, decoder, (*block).exception, values);
            }
        }
        Self::br_or_ret(this, decoder, (*catch_case).br_imm.depth, 0);
        let is_last = catch_case == (*block).base.catch_cases.back() as *const CatchCase;
        if is_last && !WasmFullDecoderTurboshaftGraphBuildingInterface::has_catch_all(decoder, block) {
            Self::bind_block_and_generate_phis(
                this,
                decoder,
                (*block).false_or_loop_or_catch_block,
                std::ptr::null_mut::<Merge<Value>>(),
                &raw mut (*block).exception as *mut OpIndex,
            );
            Self::throw_ref_op_index(this, decoder, (*block).exception.base);
        }
    }

    #[inline]
    pub unsafe fn check_cont_and_get_stack(
        this: *mut Self,
        cont_ref: Value,
        imm: *const ContIndexImmediate,
    ) -> V<Word64> {
        // 1. Null check.
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_null(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                cont_ref.get::<Object>(),
                cont_ref.base.type_,
            )),
            trap_id::TRAP_NULL_DEREFERENCE,
        );
        let stack_obj =
            V::<WasmStackObject>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                cont_ref.op.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmContinuationObject, stack_obj) as i32,
            ));
        let stack = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_external_pointer_from_object::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            V::<Object>::from_v::<WasmStackObject>(stack_obj),
            offset_of!(WasmStackObject, stack) as i32,
            WASM_STACK_MEMORY_TAG,
        );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::equal(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                V::<Any>::from_v::<Word64>(stack),
                V::<Any>::from_v::<Word64>(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_constant::<(), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        0,
                    ),
                ),
                RegisterRepresentation::word_ptr(),
            )),
            trap_id::TRAP_RESUME,
        );
        // 2. Validity check: only the continuation that was created when this stack
        // was suspended for the last time can be used to resume it.
        let stack_cont = V::<WasmContinuationObject>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                stack.base,
                LoadOpKind::raw_aligned(),
                MemoryRepresentation::uncompressed_tagged_pointer(),
                StackMemory::current_continuation_offset() as i32,
            ),
        );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tagged_equal(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                cont_ref.get::<MaybeObject>(),
                V::<MaybeObject>::from_v::<WasmContinuationObject>(stack_cont),
            )),
            trap_id::TRAP_RESUME,
        );
        // 3. Type check: the continuation signature must match the expected
        // signature.
        let expected_csig_index =
            WasmModule::canonical_type_id((*(*this).env).module, (*(*imm).cont_type).contfun_typeindex());
        let expected_id =
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::relocatable_wasm_canonical_signature_id(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                expected_csig_index.base.index,
            );
        let signature_id =
            V::<Word32>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                stack.base,
                LoadOpKind::raw_aligned(),
                MemoryRepresentation::uint32(),
                StackMemory::signature_id_offset() as i32,
            ));
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::equal(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                V::<Any>::from_v::<Word32>(signature_id),
                V::<Any>::from_v::<Word32>(expected_id),
                RegisterRepresentation::word32(),
            )),
            trap_id::TRAP_FUNC_SIG_MISMATCH,
        );
        stack
    }
}

impl TurboshaftGraphBuildingInterface {
    #[inline]
    pub unsafe fn begin_effect_handlers(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
    ) {
        (*this).resume_return_block =
            AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            ));
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            (*this).resume_return_block,
        );
    }
}

impl TurboshaftGraphBuildingInterface {
    #[inline]
    pub unsafe fn memory_init(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        imm: *const MemoryInitImmediate,
        dst: Value,
        src: *const Value,
        size: *const Value,
    ) {
        let dst_uintptr =
            Self::memory_address_to_uint_ptr_or_oob_trap(this, (*(*imm).memory.memory).address_type, dst.get::<Word>());
        rt::local!(sig, FixedSizeSignature<MachineType, 1, 6, 7>);
        {
            let mut t = rt::room!(FixedSizeSignature<MachineType, 1, 0, 1>);
            FixedSizeSignature0::<MachineType>::returns(&raw mut t, MachineType::Int32());
            FixedSizeSignature::<MachineType, 1, 0, 1>::params_2::<7>(
                sig,
                &raw mut t,
                MachineType::Pointer(),
                MachineType::Uint32(),
                MachineType::UintPtr(),
                MachineType::Uint32(),
                MachineType::Uint32(),
                MachineType::Uint32(),
            );
        }
        // TODO(14616): Fix sharedness.
        let result = V::<Word32>::from_op_index(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::call_c_initializer_list::<
                List1ReducerBase,
            >(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                sig as *const MachineSignature,
                ExternalReference::wasm_memory_init(),
                initializer_list::of(&[
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_heap_object_to_word_ptr_2::<
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        V::<HeapObject>::from_v::<WasmTrustedInstanceData>(InstanceCache::trusted_instance_data(
                            (*this).instance_cache,
                        )),
                    )
                    .base,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        (*imm).memory.base.index,
                    )
                    .base,
                    dst_uintptr.base,
                    (*src).op.base,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        (*imm).data_segment.index,
                    )
                    .base,
                    (*size).op.base,
                ]),
            ),
        );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(result),
            trap_id::TRAP_MEM_OUT_OF_BOUNDS,
        );
    }

    #[inline]
    pub unsafe fn mem_copy_bounds_check(
        this: *mut Self,
        dst_memory: *const WasmMemory,
        src_memory: *const WasmMemory,
        dst_offset: V<Word64>,
        src_offset: V<Word64>,
        size_op: V<Word64>,
    ) {
        if (*dst_memory).index == (*src_memory).index {
            // Bounds check the read and write from the same memory.
            let mem_size = Self::mem_size(this, (*src_memory).index);
            let offset_limit = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_sub(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConstOrV::<Word64, usize>::from_v(mem_size),
                ConstOrV::<Word64, usize>::from_v(size_op),
            );
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint_ptr_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word64, usize>::from_v(src_offset), ConstOrV::<Word64, usize>::from_v(offset_limit))), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint_ptr_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word64, usize>::from_v(dst_offset), ConstOrV::<Word64, usize>::from_v(offset_limit))))), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint_ptr_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word64, usize>::from_v(size_op), ConstOrV::<Word64, usize>::from_v(mem_size))))), trap_id::TRAP_MEM_OUT_OF_BOUNDS);
        } else {
            // Insert bounds checks for src and dst memories.
            let bounds_check = move |memory: *const WasmMemory, offset: V<Word64>, size_op: V<Word64>| {
                let mem_size = Self::mem_size(this, (*memory).index);
                let offset_limit = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_sub(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(mem_size),
                    ConstOrV::<Word64, usize>::from_v(size_op),
                );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint_ptr_less_than_or_equal(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConstOrV::<Word64, usize>::from_v(size_op),
                                    ConstOrV::<Word64, usize>::from_v(mem_size),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint_ptr_less_than_or_equal(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConstOrV::<Word64, usize>::from_v(offset),
                                    ConstOrV::<Word64, usize>::from_v(offset_limit),
                                ),
                            ),
                        ),
                    ),
                    trap_id::TRAP_MEM_OUT_OF_BOUNDS,
                );
            };
            bounds_check(src_memory, src_offset, size_op);
            bounds_check(dst_memory, dst_offset, size_op);
        }
    }
}

impl TurboshaftGraphBuildingInterface {
    #[inline]
    pub unsafe fn mem_fill_bounds_check(
        this: *mut Self,
        memory: *const WasmMemory,
        offset: V<Word64>,
        size_op: V<Word64>,
    ) {
        // Bounds check the write to memory.
        let mem_size = Self::mem_size(this, (*memory).index);
        let offset_limit = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_sub(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word64, usize>::from_v(mem_size),
            ConstOrV::<Word64, usize>::from_v(size_op),
        );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint_ptr_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word64, usize>::from_v(offset),
                            ConstOrV::<Word64, usize>::from_v(offset_limit),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint_ptr_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word64, usize>::from_v(size_op),
                            ConstOrV::<Word64, usize>::from_v(mem_size),
                        ),
                    ),
                ),
            ),
            trap_id::TRAP_MEM_OUT_OF_BOUNDS,
        );
    }
}

impl TurboshaftGraphBuildingInterface {
    #[inline]
    pub unsafe fn data_drop(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        imm: *const IndexImmediate,
    ) {
        let mut sig = rt::room!(FixedSizeSignature<MachineType, 0, 2, 2>);
        FixedSizeSignature0::<MachineType>::params_3(&raw mut sig, MachineType::Pointer(), MachineType::Uint32());
        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::call_c_initializer_list::<
            List1ReducerBase,
        >(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            &raw mut sig as *const MachineSignature,
            ExternalReference::wasm_data_drop(),
            initializer_list::of(
                &[
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_heap_object_to_word_ptr_2::<
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        V::<HeapObject>::from_v::<WasmTrustedInstanceData>(InstanceCache::trusted_instance_data(
                            (*this).instance_cache,
                        )),
                    )
                    .base,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        (*imm).index,
                    )
                    .base,
                ],
            ),
        );
    }

    #[inline]
    pub unsafe fn table_get(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        index: *const Value,
        result: *mut Value,
        imm: *const TableIndexImmediate,
    ) {
        let table = Self::load_table(this, decoder, imm);
        let size_smi = V::<Smi>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            table.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_signed(),
            offset_of!(WasmTableObject, current_length) as i32,
        ));
        let index_wordptr =
            Self::table_address_to_uint_ptr_or_oob_trap(this, (*(*imm).table).address_type, (*index).get::<Word>());
        let in_bounds = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint_ptr_less_than(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word64, usize>::from_v(index_wordptr),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_uint_ptr(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::untag_smi_smi_2::<(), (), (), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        size_smi,
                    ),
                ),
            ),
        );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(in_bounds),
            trap_id::TRAP_TABLE_OUT_OF_BOUNDS,
        );
        let entries = V::<FixedArray>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            table.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmTableObject, entries) as i32,
        ));
        let entry = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_fixed_array_element_word64(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            entries,
            index_wordptr,
        )
        .base;
        if matches!((*(*imm).table).type_.base.ref_type_kind(), RefTypeKind::Function) {
            // If the entry has map type Tuple2, call WasmFunctionTableGet which will
            // initialize the function table entry.
            rt::object!(
                Label<LabelBase<false, Object>>,
                resolved = Label::<LabelBase<false, Object>>::construct_assembler::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                    SelectLoweringReducer<
                        DataViewLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >,
                        >,
                    >,
                >(
                    (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                )
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                call_runtime = Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                    SelectLoweringReducer<
                        DataViewLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >,
                        >,
                    >,
                >(
                    (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                )
            );
            // The entry is a WasmFuncRef, WasmNull, or Tuple2. We can cast it
            // to HeapObject after checking for WasmNull.
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto_if::<
                LabelBase<false, Object>,
                *const TupleV<V<Object>>,
                TupleV<V<Object>>,
                TupleV<V<Object>>,
                (),
                List1ReducerBase,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_null(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        V::<Object>::from_op_index(entry),
                        WASM_FUNC_REF.base.to_value_type(),
                    ),
                    BranchHint::False,
                ),
                resolved,
                &TupleV::<V<Object>>::from_u_2::<OpIndex, OpIndex>(entry),
            );
            let entry_map = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_map_field(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                V::<Object>::from_v::<HeapObject>(V::<HeapObject>::cast_op_index(entry)),
                SharedFlag::new(false),
            );
            // TODO(jkummerow): Instead of loading the instance type, compare
            // the Tuple2Map by pointer identity.
            let instance_type = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                entry_map,
            );
            goto_if_3!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>
                        )),
                        ConstOrV::<Word32, u32>::from_v(instance_type),
                        ConstOrV::<Word32, u32>::new(instance_types::TUPLE2_TYPE as u32)
                    ),
                    BranchHint::False
                ),
                call_runtime
            );
            // Otherwise the entry is WasmFuncRef or WasmNull; we are done.
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto::<
                LabelBase<false, Object>,
                *const TupleV<V<Object>>,
                TupleV<V<Object>>,
                TupleV<V<Object>>,
                (),
                List1ReducerBase,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                resolved,
                &TupleV::<V<Object>>::from_u_2::<OpIndex, OpIndex>(entry),
            );
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                call_runtime,
                SourceLocation::current_if_debug(),
            )
            .parts();
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto::<
                LabelBase<false, Object>,
                *const TupleV<V<Object>>,
                TupleV<V<Object>>,
                TupleV<V<Object>>,
                (),
                List1ReducerBase,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                resolved,
                &TupleV::<V<Object>>::from_u(Self::call_builtin_through_jumptable_wasm_function_table_get(
                    this,
                    decoder,
                    initializer_list::of(&[
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int_ptr_constant(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            (*imm).base.index as isize,
                        )
                        .base,
                        index_wordptr.base,
                    ]),
                    CheckForException::No,
                )),
            );
            let resolved_entry =
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                    LabelBase<false, Object>,
                    TupleBoolV<V<Object>>,
                    List1ReducerBase,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    resolved,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .1;
            (*result).op = V::<Any>::from_v::<Object>(resolved_entry);
        } else {
            (*result).op = V::<Any>::from_op_index(entry);
        }
        (*result).op =
            V::<Any>::from_op_index(Self::annotate_result_if_reference(this, (*result).op.base, (*(*imm).table).type_));
    }

    #[inline]
    pub unsafe fn table_grow(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        imm: *const TableIndexImmediate,
        value: *const Value,
        delta: *const Value,
        result: *mut Value,
    ) {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            end = Label::<LabelBase<false, Word32>>::construct_assembler::<
                AssemblerDataViewLoweringReducerVariableReducer,
                SelectLoweringReducer<
                    DataViewLoweringReducer<
                        VariableReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >,
                    >,
                >,
            >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // If `delta` is OOB, return -1.
        let delta_wordptr: V<Word64> = if !WasmTable::is_table64((*imm).table) {
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_uint_ptr(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                (*delta).get::<Word32>(),
            )
        } else {
            (*delta).get::<Word64>()
        };
        let call_result =
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::untag_smi_smi_2::<(), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                Self::call_builtin_through_jumptable_wasm_table_grow(
                    this,
                    decoder,
                    initializer_list::of(&[
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::smi_constant(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            Smi::from_int((*imm).base.index as i32),
                        )
                        .base,
                        delta_wordptr.base,
                        (*value).op.base,
                    ]),
                    CheckForException::No,
                ),
            );
        goto_3!(this, end, call_result);
        let result_i32 = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
            List1ReducerBase,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            end,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        if WasmTable::is_table64((*imm).table) {
            (*result).op = V::<Any>::from_v::<Word64>(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_int64(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(result_i32),
                ),
            );
        } else {
            (*result).op = V::<Any>::from_v::<Word32>(result_i32);
        }
    }

    #[inline]
    pub unsafe fn table_size(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        imm: *const TableIndexImmediate,
        result: *mut Value,
    ) {
        let table = Self::load_table(this, decoder, imm);
        let size_word32 =
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::untag_smi_smi_2::<(), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                V::<Smi>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    table.base,
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::tagged_signed(),
                    offset_of!(WasmTableObject, current_length) as i32,
                )),
            );
        if WasmTable::is_table64((*imm).table) {
            (*result).op = V::<Any>::from_v::<Word64>(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_uint64(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(size_word32),
                ),
            );
        } else {
            (*result).op = V::<Any>::from_v::<Word32>(size_word32);
        }
    }

    #[inline]
    pub unsafe fn waitqueue_notify(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        waitqueue: *const Value,
        max_waiters: *const Value,
        result: *mut Value,
    ) {
        // Use an explicit null check. This instruction is not performance critical.
        if !V8_FLAGS.wasm_skip_null_checks.to_bool() && (*waitqueue).base.type_.base.is_nullable() {
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_null(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    (*waitqueue).get::<Object>(),
                    WASM_ANY_REF.base.to_value_type(),
                )),
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let mut sig = rt::room!(FixedSizeSignature<MachineType, 1, 2, 3>);
        {
            let mut t = rt::room!(FixedSizeSignature<MachineType, 1, 0, 1>);
            FixedSizeSignature0::<MachineType>::returns(&raw mut t, MachineType::Int32());
            FixedSizeSignature::<MachineType, 1, 0, 1>::params_4(
                &raw mut sig,
                &raw mut t,
                MachineType::Pointer(),
                MachineType::Int32(),
            );
        }
        (*result).op = V::<Any>::from_op_index(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::call_c_initializer_list::<
                List1ReducerBase,
            >(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                &raw mut sig as *const MachineSignature,
                ExternalReference::wasm_waitqueue_notify(),
                initializer_list::of(&[
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_heap_object_to_word_ptr_2::<
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        (*waitqueue).get::<HeapObject>(),
                    )
                    .base,
                    (*max_waiters).op.base,
                ]),
            ),
        );
    }

    #[inline]
    pub unsafe fn array_copy(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        dst: *const Value,
        dst_index: *const Value,
        src: *const Value,
        src_index: *const Value,
        src_imm: *const ArrayIndexImmediate,
        length: *const Value,
    ) {
        let src_array = (*src).get::<Union<WasmArray, WasmNull>>();
        let dst_array = (*dst).get::<Union<WasmArray, WasmNull>>();
        Self::bounds_check_array_with_length(
            this,
            dst_array,
            (*dst_index).get::<Word32>(),
            (*length).get::<Word32>(),
            if (*dst).base.type_.base.is_nullable() {
                CheckForNull::WithNullCheck
            } else {
                CheckForNull::WithoutNullCheck
            },
            (*dst).base.type_.base.is_shared(),
        );
        Self::bounds_check_array_with_length(
            this,
            src_array,
            (*src_index).get::<Word32>(),
            (*length).get::<Word32>(),
            if (*src).base.type_.base.is_nullable() {
                CheckForNull::WithNullCheck
            } else {
                CheckForNull::WithoutNullCheck
            },
            (*src).base.type_.base.is_shared(),
        );
        let element_type = (*(*src_imm).array_type).element_type();
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if_not(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                ConstOrV::<Word32, u32>::from_v((*length).get::<Word32>()),
                                ConstOrV::<Word32, u32>::new(0),
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // Values determined by test/mjsunit/wasm/array-copy-benchmark.js on x64.
                    let array_copy_max_loop_length: i32 = match element_type.base.kind() {
                        ValueKind::I32 | ValueKind::I64 | ValueKind::I8 | ValueKind::I16 => 20,
                        ValueKind::F16 | ValueKind::F32 | ValueKind::F64 => 35,
                        ValueKind::S128 => 100,
                        ValueKind::Ref | ValueKind::RefNull => 15,
                        ValueKind::Void | ValueKind::Top | ValueKind::Bottom => unreachable!(),
                    };
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    &raw mut state,
                                );
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::new(array_copy_max_loop_length as u32), ConstOrV::<Word32, u32>::from_v((*length).get::<Word32>())), BranchHint::None), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // Builtin
                                let mut arg_types: [MachineType; 5] = [
                                    MachineType::TaggedPointer(),
                                    MachineType::Uint32(),
                                    MachineType::TaggedPointer(),
                                    MachineType::Uint32(),
                                    MachineType::Uint32(),
                                ];
                                let sig = MachineSignature::new(0, 5, &raw mut arg_types as *const MachineType);
                                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::call_c_initializer_list::<List1ReducerBase>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>, &raw const sig, ExternalReference::wasm_array_copy(), initializer_list::of(&[dst_array.base, (*dst_index).op.base, src_array.base, (*src_index).op.base, (*length).op.base]));
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let src_end_index =
                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_sub(
                                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >,
                                        )),
                                        ConstOrV::<Word32, u32>::from_v(
                                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add(
                                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >::asm(
                                                    this as *mut WasmGraphBuilderBase<
                                                        AssemblerDataViewLoweringReducerVariableReducer,
                                                    >,
                                                )),
                                                ConstOrV::<Word32, u32>::from_v((*src_index).get::<Word32>()),
                                                ConstOrV::<Word32, u32>::from_v((*length).get::<Word32>()),
                                            ),
                                        ),
                                        ConstOrV::<Word32, u32>::new(1),
                                    );
                                {
                                    let mut state =
                                        rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                        } else if iteration == 0
                                            && {
                                                bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_v((*src_index).get::<Word32>()), ConstOrV::<Word32, u32>::from_v((*dst_index).get::<Word32>())), BranchHint::None), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            // Reverse
                                            let dst_end_index = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_sub(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_v((*dst_index).get::<Word32>()), ConstOrV::<Word32, u32>::from_v((*length).get::<Word32>()))), ConstOrV::<Word32, u32>::new(1));
                                            rt::object!(ScopedVar<Word32, AssemblerDataViewLoweringReducerVariableReducer>, src_index_loop = ScopedVar::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::construct_const_or_v::<Self, u32, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(this, ConstOrV::<Word32, u32>::from_v(src_end_index)));
                                            rt::object!(ScopedVar<Word32, AssemblerDataViewLoweringReducerVariableReducer>, dst_index_loop = ScopedVar::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::construct_const_or_v::<Self, u32, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(this, ConstOrV::<Word32, u32>::from_v(dst_end_index)));
                                            {
                                                rt::local!(parts, TupleBoolLoopLabel);
                                                {
                                                    rt::temp!(t, function_2<V<Word32>>);
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_while(parts, rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), {
                                                        function_2::<V<Word32>>::construct::<TurboshaftGraphBuildingInterfaceArrayCopyClosure>(t.p(), TurboshaftGraphBuildingInterfaceArrayCopyClosure { this_: this });
                                                        t.live()
                                                    });
                                                }
                                                let _parts = rt::guard(parts);
                                                let run_loop_5818 = &raw mut (*parts).__base.base___tuple_leaf.__value;
                                                let loop_header_xx =
                                                    &raw mut (*parts).__base.base___tuple_leaf_.__value;
                                                let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
                                                while *run_loop_5818 {
                                                    let value = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::array_get::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), src_array, Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::to_word32_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(src_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>), (*src_imm).array_type, true, optional::<u8>::new_2(), (*src).base.type_.base.is_shared());
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::array_set::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), dst_array, Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::to_word32_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(dst_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>), value, element_type, (*dst).base.type_.base.is_shared(), optional::<u8>::new_2(), array_index_immediate_to_write_barrier(src_imm), ArraySetOpKind::Assign);
                                                    {
                                                        let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                                                        let mut iteration: i32 = 0;
                                                        let mut bound = false as i32;
                                                        while iteration < 3 {
                                                            if iteration == 2 {
                                                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                            } else if iteration == 0
                                                                && {
                                                                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_v((*src_index).get::<Word32>()), Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::to_word32_const_or_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(src_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>)), BranchHint::None), &raw mut state) as i32;
                                                                    bound
                                                                } != 0
                                                            {
                                                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), loop_exit_xx, rt::zeroed!(tuple_0));
                                                            }
                                                            if bound != 0 {
                                                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                            }
                                                            bound = false as i32;
                                                            iteration += 1;
                                                        }
                                                    }
                                                    Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::assign::<ConstOrV<Word32, u32>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(src_index_loop as *mut Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_sub(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::to_word32_const_or_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(src_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>), ConstOrV::<Word32, u32>::new(1))));
                                                    Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::assign::<ConstOrV<Word32, u32>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(dst_index_loop as *mut Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_sub(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::to_word32_const_or_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(dst_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>), ConstOrV::<Word32, u32>::new(1))));
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_while_loop(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), loop_header_xx, loop_exit_xx);
                                                    *run_loop_5818 = false;
                                                }
                                            }
                                        } else if iteration == 1
                                            && {
                                                bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            rt::object!(ScopedVar<Word32, AssemblerDataViewLoweringReducerVariableReducer>, src_index_loop = ScopedVar::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::construct_const_or_v::<Self, u32, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(this, ConstOrV::<Word32, u32>::from_v((*src_index).get::<Word32>())));
                                            rt::object!(ScopedVar<Word32, AssemblerDataViewLoweringReducerVariableReducer>, dst_index_loop = ScopedVar::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::construct_const_or_v::<Self, u32, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(this, ConstOrV::<Word32, u32>::from_v((*dst_index).get::<Word32>())));
                                            {
                                                rt::local!(parts, TupleBoolLoopLabel);
                                                {
                                                    rt::temp!(t, function_2<V<Word32>>);
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_while(parts, rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), {
                                                        function_2::<V<Word32>>::construct::<TurboshaftGraphBuildingInterfaceArrayCopyClosure_2>(t.p(), TurboshaftGraphBuildingInterfaceArrayCopyClosure_2 { this_: this });
                                                        t.live()
                                                    });
                                                }
                                                let _parts = rt::guard(parts);
                                                let run_loop_5837 = &raw mut (*parts).__base.base___tuple_leaf.__value;
                                                let loop_header_xx =
                                                    &raw mut (*parts).__base.base___tuple_leaf_.__value;
                                                let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
                                                while *run_loop_5837 {
                                                    let value = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::array_get::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), src_array, Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::to_word32_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(src_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>), (*src_imm).array_type, true, optional::<u8>::new_2(), (*src).base.type_.base.is_shared());
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::array_set::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), dst_array, Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::to_word32_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(dst_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>), value, element_type, (*dst).base.type_.base.is_shared(), optional::<u8>::new_2(), array_index_immediate_to_write_barrier(src_imm), ArraySetOpKind::Assign);
                                                    {
                                                        let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                                                        let mut iteration: i32 = 0;
                                                        let mut bound = false as i32;
                                                        while iteration < 3 {
                                                            if iteration == 2 {
                                                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                            } else if iteration == 0
                                                                && {
                                                                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::to_word32_const_or_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(src_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>), ConstOrV::<Word32, u32>::from_v(src_end_index)), BranchHint::None), &raw mut state) as i32;
                                                                    bound
                                                                } != 0
                                                            {
                                                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), loop_exit_xx, rt::zeroed!(tuple_0));
                                                            }
                                                            if bound != 0 {
                                                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                            }
                                                            bound = false as i32;
                                                            iteration += 1;
                                                        }
                                                    }
                                                    Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::assign::<ConstOrV<Word32, u32>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(src_index_loop as *mut Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::to_word32_const_or_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(src_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>), ConstOrV::<Word32, u32>::new(1))));
                                                    Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::assign::<ConstOrV<Word32, u32>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(dst_index_loop as *mut Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::to_word32_const_or_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(dst_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>), ConstOrV::<Word32, u32>::new(1))));
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_while_loop(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), loop_header_xx, loop_exit_xx);
                                                    *run_loop_5837 = false;
                                                }
                                            }
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                        }
                                        bound = false as i32;
                                        iteration += 1;
                                    }
                                }
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
    }
}

impl TurboshaftGraphBuildingInterfaceArrayCopyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<Word32> {
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::resolve_word32_3(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                (*this).this_ as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            &ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        (*this).this_ as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    1,
                ),
            ),
        )
    }
}

impl TurboshaftGraphBuildingInterfaceArrayCopyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<Word32> {
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::resolve_word32_3(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                (*this).this_ as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            &ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        (*this).this_ as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    1,
                ),
            ),
        )
    }
}

impl TurboshaftGraphBuildingInterface {
    #[inline]
    pub unsafe fn ref_i31(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        input: Value,
        result: *mut Value,
    ) {
        let shifted = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_shift_left(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(input.get::<Word32>()),
            ConstOrV::<Word32, u32>::new((SMI_TAG_SIZE + SMI_SHIFT_SIZE) as u32),
        );
        (*result).op = V::<Any>::from_v::<Word64>(
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_uint_ptr(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                shifted,
            ),
        );
        (*result).op =
            V::<Any>::from_v::<Smi>(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                Smi,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_word_ptr_to_smi_2::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    (*result).get::<Word64>(),
                ),
                (*result).base.type_,
            ));
    }

    #[inline]
    pub unsafe fn i31_get_u(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        input: Value,
        result: *mut Value,
    ) {
        let input_non_null = Self::null_check(this, input, trap_id::TRAP_NULL_DEREFERENCE);
        (*result).op = V::<Any>::from_v::<Word32>(
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_shift_right_logical_2(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word_ptr_to_word32(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_tagged_to_word_ptr::<
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                input_non_null,
                            ),
                        ),
                    ),
                ),
                ConstOrV::<Word32, u32>::new((SMI_TAG_SIZE + SMI_SHIFT_SIZE) as u32),
            ),
        );
    }

    #[inline]
    pub unsafe fn string_eq_impl(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        a: V<String>,
        b: V<String>,
        a_type: ValueType,
        b_type: ValueType,
    ) -> V<Word32> {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct_assembler::<
                AssemblerDataViewLoweringReducerVariableReducer,
                SelectLoweringReducer<
                    DataViewLoweringReducer<
                        VariableReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >,
                    >,
                >,
            >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Covers "identical string pointer" and "both are null" cases.
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto_if::<
            LabelBase<false, Word32>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    V::<MaybeObject>::from_v::<String>(a),
                    V::<MaybeObject>::from_v::<String>(b),
                ),
                BranchHint::None,
            ),
            done,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    1,
                ),
            ),
        );
        if a_type.base.is_nullable() {
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto_if::<
                LabelBase<false, Word32>,
                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                TupleV<V<Word32>>,
                TupleConstOrV<ConstOrV<Word32, u32>>,
                (),
                List1ReducerBase,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_null(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        V::<Object>::from_v::<String>(a),
                        a_type,
                    ),
                    BranchHint::None,
                ),
                done,
                &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        0,
                    ),
                ),
            );
        }
        if b_type.base.is_nullable() {
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto_if::<
                LabelBase<false, Word32>,
                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                TupleV<V<Word32>>,
                TupleConstOrV<ConstOrV<Word32, u32>>,
                (),
                List1ReducerBase,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_null(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        V::<Object>::from_v::<String>(b),
                        b_type,
                    ),
                    BranchHint::None,
                ),
                done,
                &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        0,
                    ),
                ),
            );
        }
        // Strings with unequal lengths can't be equal.
        let a_length =
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_field::<Word32, (), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                V::<Object>::from_v::<String>(a),
                &AccessBuilder::for_string_length(),
            );
        let b_length =
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_field::<Word32, (), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                V::<Object>::from_v::<String>(b),
                &AccessBuilder::for_string_length(),
            );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto_if_not::<
            LabelBase<false, Word32>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(a_length),
                    ConstOrV::<Word32, u32>::from_v(b_length),
                ),
                BranchHint::None,
            ),
            done,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    0,
                ),
            ),
        );
        // Comparing the strings' hashes before calling the builtin has been tried,
        // but isn't likely to be useful unless Wasm gains an ability to trigger
        // string hash computation (or internalization, for that matter).

        let length = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_int_ptr(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(a_length),
        );
        let result = Self::call_builtin_by_pointer(
            this,
            decoder,
            initializer_list::of(&[a.base, b.base, length.base]),
            CheckForException::No,
        );
        goto_3!(
            this,
            done,
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_root_constant(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>
                )),
                V::<Object>::from_v::<Boolean>(result),
                RootIndex::TrueValue
            )
        );
        let eq_result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
            List1ReducerBase,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        eq_result
    }

    #[inline]
    pub unsafe fn get_code_unit_impl(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        string: V<String>,
        offset: V<Word32>,
    ) -> V<Word32> {
        let prepare = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::string_prepare_for_get_code_unit(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            V::<Object>::from_v::<String>(string),
        );
        let base = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection_object(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            prepare,
        );
        let base_offset =
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection_word_with_bits::<TupleObject, 1>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                prepare,
            );
        let charwidth_shift = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection::<TupleObject, 2>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            prepare,
        );
        // Bounds check.
        let length = Self::load_string_length(this, V::<Object>::from_v::<String>(string));
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(offset),
                    ConstOrV::<Word32, u32>::from_v(length),
                ),
            ),
            trap_id::TRAP_STRING_OFFSET_OUT_OF_BOUNDS,
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            onebyte = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerDataViewLoweringReducerVariableReducer,
                SelectLoweringReducer<
                    DataViewLoweringReducer<
                        VariableReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >,
                    >,
                >,
            >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            bailout = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerDataViewLoweringReducerVariableReducer,
                SelectLoweringReducer<
                    DataViewLoweringReducer<
                        VariableReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >,
                    >,
                >,
            >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct_assembler::<
                AssemblerDataViewLoweringReducerVariableReducer,
                SelectLoweringReducer<
                    DataViewLoweringReducer<
                        VariableReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >,
                    >,
                >,
            >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        goto_if_3!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>
                    )),
                    ConstOrV::<Word32, u32>::from_v(charwidth_shift),
                    ConstOrV::<Word32, u32>::new(CHAR_WIDTH_BAILOUT_SENTINEL as u32)
                ),
                BranchHint::False
            ),
            bailout
        );
        goto_if_3!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>
                    )),
                    ConstOrV::<Word32, u32>::from_v(charwidth_shift),
                    ConstOrV::<Word32, u32>::new(0)
                ),
                BranchHint::None
            ),
            onebyte
        );
        // Two-byte.
        let mut object_offset = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_mul(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_int_ptr(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(offset),
                        ),
                    ),
                    ConstOrV::<Word64, usize>::new(2),
                ),
            ),
            ConstOrV::<Word64, usize>::from_v(base_offset),
        );
        // Bitcast the tagged to a wordptr as the offset already contains the
        // HEAP_OBJECT_TAG handling. Furthermore, in case of external strings the
        // tagged value is a smi 0, which doesn't really encode a tagged load.
        let mut base_ptr = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_tagged_to_word_ptr::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            base,
        );
        let mut result_value = V::<Word32>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_optional_op_index_u8::<
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                base_ptr.base,
                OptionalOpIndex::from_op_index(object_offset.base),
                LoadOpKind::raw_aligned().immutable(),
                MemoryRepresentation::uint16(),
                0,
                0,
            ),
        );
        goto_3!(this, done, result_value);
        // One-byte.
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            onebyte,
            SourceLocation::current_if_debug(),
        )
        .parts();
        object_offset = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_int_ptr(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(offset),
                ),
            ),
            ConstOrV::<Word64, usize>::from_v(base_offset),
        );
        // Bitcast the tagged to a wordptr as the offset already contains the
        // HEAP_OBJECT_TAG handling. Furthermore, in case of external strings the
        // tagged value is a smi 0, which doesn't really encode a tagged load.
        base_ptr = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_tagged_to_word_ptr::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            base,
        );
        result_value = V::<Word32>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_optional_op_index_u8::<
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                base_ptr.base,
                OptionalOpIndex::from_op_index(object_offset.base),
                LoadOpKind::raw_aligned().immutable(),
                MemoryRepresentation::uint8(),
                0,
                0,
            ),
        );
        goto_3!(this, done, result_value);
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            bailout,
            SourceLocation::current_if_debug(),
        )
        .parts();
        goto_3!(
            this,
            done,
            Self::call_builtin_through_jumptable_wasm_string_view_wtf16_get_code_unit(
                this,
                decoder,
                initializer_list::of(&[string.base, offset.base]),
                CheckForException::No
            )
        );
        let final_result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
            List1ReducerBase,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        // Make sure the original string is kept alive as long as we're operating
        // on pointers extracted from it (otherwise e.g. external strings' resources
        // might get freed prematurely).
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::retain::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            V::<Object>::from_v::<String>(string),
        );
        final_result
    }

    #[inline]
    pub unsafe fn string_code_point_at(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        string: V<String>,
        offset: V<Word32>,
    ) -> V<Word32> {
        let prepare = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::string_prepare_for_get_code_unit(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            V::<Object>::from_v::<String>(string),
        );
        let base = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection_object(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            prepare,
        );
        let base_offset =
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection_word_with_bits::<TupleObject, 1>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                prepare,
            );
        let charwidth_shift = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection::<TupleObject, 2>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            prepare,
        );
        // Bounds check.
        let length = Self::load_string_length(this, V::<Object>::from_v::<String>(string));
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(offset),
                    ConstOrV::<Word32, u32>::from_v(length),
                ),
            ),
            trap_id::TRAP_STRING_OFFSET_OUT_OF_BOUNDS,
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            onebyte = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerDataViewLoweringReducerVariableReducer,
                SelectLoweringReducer<
                    DataViewLoweringReducer<
                        VariableReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >,
                    >,
                >,
            >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            bailout = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerDataViewLoweringReducerVariableReducer,
                SelectLoweringReducer<
                    DataViewLoweringReducer<
                        VariableReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >,
                    >,
                >,
            >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct_assembler::<
                AssemblerDataViewLoweringReducerVariableReducer,
                SelectLoweringReducer<
                    DataViewLoweringReducer<
                        VariableReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >,
                    >,
                >,
            >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        goto_if_3!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>
                    )),
                    ConstOrV::<Word32, u32>::from_v(charwidth_shift),
                    ConstOrV::<Word32, u32>::new(CHAR_WIDTH_BAILOUT_SENTINEL as u32)
                ),
                BranchHint::None
            ),
            bailout
        );
        goto_if_3!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>
                    )),
                    ConstOrV::<Word32, u32>::from_v(charwidth_shift),
                    ConstOrV::<Word32, u32>::new(0)
                ),
                BranchHint::None
            ),
            onebyte
        );
        // Two-byte.
        let mut object_offset = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_mul(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_int_ptr(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(offset),
                        ),
                    ),
                    ConstOrV::<Word64, usize>::new(2),
                ),
            ),
            ConstOrV::<Word64, usize>::from_v(base_offset),
        );
        // Bitcast the tagged to a wordptr as the offset already contains the
        // HEAP_OBJECT_TAG handling. Furthermore, in case of external strings the
        // tagged value is a smi 0, which doesn't really encode a tagged load.
        let mut base_ptr = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_tagged_to_word_ptr::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            base,
        );
        let lead = V::<Word32>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_optional_op_index_u8::<
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                base_ptr.base,
                OptionalOpIndex::from_op_index(object_offset.base),
                LoadOpKind::raw_aligned().immutable(),
                MemoryRepresentation::uint16(),
                0,
                0,
            ),
        );
        let is_lead_surrogate = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(lead),
                    ConstOrV::<Word32, u32>::new(0xFC00),
                ),
            ),
            ConstOrV::<Word32, u32>::new(0xD800),
        );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto_if_not::<
            LabelBase<false, Word32>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConditionWithHint::new(is_lead_surrogate, BranchHint::None),
            done,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(lead),
        );
        let trail_offset = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(offset),
            ConstOrV::<Word32, u32>::new(1),
        );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto_if_not::<
            LabelBase<false, Word32>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(trail_offset),
                    ConstOrV::<Word32, u32>::from_v(length),
                ),
                BranchHint::None,
            ),
            done,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(lead),
        );
        let trail = V::<Word32>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_optional_op_index_u8::<
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                base_ptr.base,
                OptionalOpIndex::from_op_index(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_add(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word64, usize>::from_v(object_offset),
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int_ptr_constant(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                2,
                            ),
                        ),
                    )
                    .base,
                ),
                LoadOpKind::raw_aligned().immutable(),
                MemoryRepresentation::uint16(),
                0,
                0,
            ),
        );
        let is_trail_surrogate = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(trail),
                    ConstOrV::<Word32, u32>::new(0xFC00),
                ),
            ),
            ConstOrV::<Word32, u32>::new(0xDC00),
        );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto_if_not::<
            LabelBase<false, Word32>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConditionWithHint::new(is_trail_surrogate, BranchHint::None),
            done,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(lead),
        );
        let surrogate_bias = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            0x10000 - (0xD800 << 10) - 0xDC00,
        );
        let mut result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_shift_left(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(lead),
                    ConstOrV::<Word32, u32>::new(10),
                ),
            ),
            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConstOrV::<Word32, u32>::from_v(trail),
                ConstOrV::<Word32, u32>::from_v(surrogate_bias),
            )),
        );
        goto_3!(this, done, result);
        // One-byte.
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            onebyte,
            SourceLocation::current_if_debug(),
        )
        .parts();
        object_offset = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_int_ptr(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(offset),
                ),
            ),
            ConstOrV::<Word64, usize>::from_v(base_offset),
        );
        // Bitcast the tagged to a wordptr as the offset already contains the
        // HEAP_OBJECT_TAG handling. Furthermore, in case of external strings the
        // tagged value is a smi 0, which doesn't really encode a tagged load.
        base_ptr = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_tagged_to_word_ptr::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            base,
        );
        result = V::<Word32>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_optional_op_index_u8::<
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                base_ptr.base,
                OptionalOpIndex::from_op_index(object_offset.base),
                LoadOpKind::raw_aligned().immutable(),
                MemoryRepresentation::uint8(),
                0,
                0,
            ),
        );
        goto_3!(this, done, result);
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            bailout,
            SourceLocation::current_if_debug(),
        )
        .parts();
        goto_3!(
            this,
            done,
            Self::call_builtin_through_jumptable_wasm_string_code_point_at(
                this,
                decoder,
                initializer_list::of(&[string.base, offset.base]),
                CheckForException::No
            )
        );
        let final_result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
            List1ReducerBase,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        // Make sure the original string is kept alive as long as we're operating
        // on pointers extracted from it (otherwise e.g. external strings' resources
        // might get freed prematurely).
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::retain::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            V::<Object>::from_v::<String>(string),
        );
        final_result
    }

    #[inline]
    pub unsafe fn string_compare(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        lhs: Value,
        rhs: *const Value,
        result: *mut Value,
    ) {
        let lhs_val = V::<String>::cast::<Object>(Self::null_check(this, lhs, trap_id::TRAP_NULL_DEREFERENCE));
        let rhs_val = V::<String>::cast::<Object>(Self::null_check(this, *rhs, trap_id::TRAP_NULL_DEREFERENCE));
        (*result).op =
            V::<Any>::from_v::<Word32>(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::untag_smi_smi_2::<
                (),
                (),
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                Self::call_builtin_through_jumptable_wasm_string_compare(
                    this,
                    decoder,
                    initializer_list::of(&[lhs_val.base, rhs_val.base]),
                    CheckForException::No,
                ),
            ));
    }

    #[inline]
    pub unsafe fn string_hash(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        string: Value,
        result: *mut Value,
    ) {
        let string_val = V::<String>::cast::<Object>(Self::null_check(this, string, trap_id::TRAP_NULL_DEREFERENCE));
        rt::object!(
            Label<LabelBase_2<false>>,
            runtime_label = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerDataViewLoweringReducerVariableReducer,
                SelectLoweringReducer<
                    DataViewLoweringReducer<
                        VariableReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >,
                    >,
                >,
            >(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase<false, Word32>>,
            end_label = Label::<LabelBase<false, Word32>>::construct_assembler::<
                AssemblerDataViewLoweringReducerVariableReducer,
                SelectLoweringReducer<
                    DataViewLoweringReducer<
                        VariableReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >,
                    >,
                >,
            >(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let raw_hash =
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_field::<Word32, (), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                V::<Object>::from_v::<String>(string_val),
                &AccessBuilder::for_name_raw_hash_field(),
            );
        let hash_not_computed_mask = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            Name::HASH_NOT_COMPUTED_MASK,
        );
        let hash_not_computed = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(raw_hash),
            ConstOrV::<Word32, u32>::from_v(hash_not_computed_mask),
        );
        goto_if_3!(this, ConditionWithHint::new(hash_not_computed, BranchHint::None), runtime_label);
        // Fast path if hash is already computed: Decode raw hash value.
        let hash = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_shift_right_logical_2(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(raw_hash),
            ConstOrV::<Word32, u32>::new(BIT_FIELD_SHIFT_2 as u32),
        );
        goto_3!(this, end_label, hash);
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            runtime_label,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let hash_runtime = Self::call_builtin_through_jumptable_wasm_string_hash(
            this,
            decoder,
            initializer_list::of(&[string_val.base]),
            CheckForException::No,
        );
        goto_3!(this, end_label, hash_runtime);
        let hash_val = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
            List1ReducerBase,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            end_label,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        (*result).op = V::<Any>::from_v::<Word32>(hash_val);
    }
}

impl TurboshaftGraphBuildingInterface {
    #[inline]
    pub unsafe fn un_op_impl(this: *mut Self, opcode: WasmOpcode, arg: OpIndex, input_type: ValueType) -> OpIndex {
        match opcode {
            EXPR_I32_EQZ => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                    ConstOrV::<Word32, u32>::new(0),
                )
                .base
            }
            EXPR_F32_ABS => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_abs::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float32, f32>::from_op_index(arg),
                )
                .base
            }
            EXPR_F32_NEG => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_negate::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float32, f32>::from_op_index(arg),
                )
                .base
            }
            EXPR_F32_SQRT => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_sqrt::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float32, f32>::from_op_index(arg),
                )
                .base
            }
            EXPR_F64_ABS => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_abs::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_op_index(arg),
                )
                .base
            }
            EXPR_F64_NEG => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_negate::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_op_index(arg),
                )
                .base
            }
            EXPR_F64_SQRT => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_sqrt::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_op_index(arg),
                )
                .base
            }
            EXPR_I32_S_CONVERT_F32 => {
                let truncated =
                    V::<Float32>::from_op_index(Self::un_op_impl(this, EXPR_F32_TRUNC, arg, WASM_F32.to_value_type()));
                let result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_float32_to_int32_overflow_to_min::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float32, f32>::from_v(truncated));
                let converted_back =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_float32::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(result),
                    );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_equal(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConstOrV::<Float32, f32>::from_v(converted_back),
                                    ConstOrV::<Float32, f32>::from_v(truncated),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(0),
                        ),
                    ),
                    trap_id::TRAP_FLOAT_UNREPRESENTABLE,
                );
                result.base
            }
            EXPR_I32_U_CONVERT_F32 => {
                let truncated =
                    V::<Float32>::from_op_index(Self::un_op_impl(this, EXPR_F32_TRUNC, arg, WASM_F32.to_value_type()));
                let result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_float32_to_uint32_overflow_to_min::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float32, f32>::from_v(truncated));
                let converted_back =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_float32(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(result),
                    );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_equal(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConstOrV::<Float32, f32>::from_v(converted_back),
                                    ConstOrV::<Float32, f32>::from_v(truncated),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(0),
                        ),
                    ),
                    trap_id::TRAP_FLOAT_UNREPRESENTABLE,
                );
                result.base
            }
            EXPR_I32_S_CONVERT_F64 => {
                let truncated =
                    V::<Float64>::from_op_index(Self::un_op_impl(this, EXPR_F64_TRUNC, arg, WASM_F64.to_value_type()));
                let result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_float64_to_int32_overflow_undefined_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float64, f64>::from_v(truncated));
                let converted_back =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_float64(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(result),
                    );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_equal(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConstOrV::<Float64, f64>::from_v(converted_back),
                                    ConstOrV::<Float64, f64>::from_v(truncated),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(0),
                        ),
                    ),
                    trap_id::TRAP_FLOAT_UNREPRESENTABLE,
                );
                result.base
            }
            EXPR_I32_U_CONVERT_F64 => {
                let truncated =
                    V::<Float64>::from_op_index(Self::un_op_impl(this, EXPR_F64_TRUNC, arg, WASM_F64.to_value_type()));
                let result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_float64_to_uint32_overflow_to_min(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float64, f64>::from_v(truncated));
                let converted_back =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_float64(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(result),
                    );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_equal(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConstOrV::<Float64, f64>::from_v(converted_back),
                                    ConstOrV::<Float64, f64>::from_v(truncated),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(0),
                        ),
                    ),
                    trap_id::TRAP_FLOAT_UNREPRESENTABLE,
                );
                result.base
            }
            EXPR_I64_S_CONVERT_F32 => {
                if is64() {
                    Self::extract_truncation_projections(
                        this,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::try_truncate_float32_to_int64::<
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            V::<Float32>::from_op_index(arg),
                        ),
                    )
                    .base
                } else {
                    Self::build_ccall_convert_float(
                        this,
                        arg,
                        MemoryRepresentation::float32(),
                        ExternalReference::wasm_float32_to_int64(),
                    )
                }
            }
            EXPR_I64_U_CONVERT_F32 => {
                if is64() {
                    Self::extract_truncation_projections(
                        this,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::try_truncate_float32_to_uint64::<
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            V::<Float32>::from_op_index(arg),
                        ),
                    )
                    .base
                } else {
                    Self::build_ccall_convert_float(
                        this,
                        arg,
                        MemoryRepresentation::float32(),
                        ExternalReference::wasm_float32_to_uint64(),
                    )
                }
            }
            EXPR_I64_S_CONVERT_F64 => {
                if is64() {
                    Self::extract_truncation_projections(
                        this,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::try_truncate_float64_to_int64::<
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            V::<Float64>::from_op_index(arg),
                        ),
                    )
                    .base
                } else {
                    Self::build_ccall_convert_float(
                        this,
                        arg,
                        MemoryRepresentation::float64(),
                        ExternalReference::wasm_float64_to_int64(),
                    )
                }
            }
            EXPR_I64_U_CONVERT_F64 => {
                if is64() {
                    Self::extract_truncation_projections(
                        this,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::try_truncate_float64_to_uint64::<
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            V::<Float64>::from_op_index(arg),
                        ),
                    )
                    .base
                } else {
                    Self::build_ccall_convert_float(
                        this,
                        arg,
                        MemoryRepresentation::float64(),
                        ExternalReference::wasm_float64_to_uint64(),
                    )
                }
            }
            EXPR_F64_S_CONVERT_I32 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_float64(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base
            }
            EXPR_F64_U_CONVERT_I32 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_float64(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base
            }
            EXPR_F32_S_CONVERT_I32 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_float32::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base
            }
            EXPR_F32_U_CONVERT_I32 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_float32(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base
            }
            EXPR_I32_S_CONVERT_SAT_F32 => {
                let truncated =
                    V::<Float32>::from_op_index(Self::un_op_impl(this, EXPR_F32_TRUNC, arg, WASM_F32.to_value_type()));
                let converted = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_float32_to_int32_overflow_undefined::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float32, f32>::from_v(truncated));
                let converted_back =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_float32::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(converted),
                    );
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct_assembler::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                        SelectLoweringReducer<
                            DataViewLoweringReducer<
                                VariableReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                >,
                            >,
                        >,
                    >(
                        (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound =
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_equal(
                                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >,
                                            )),
                                            ConstOrV::<Float32, f32>::from_v(truncated),
                                            ConstOrV::<Float32, f32>::from_v(converted_back),
                                        ),
                                        BranchHint::True,
                                    ),
                                    &raw mut state,
                                ) as i32;
                            bound
                        } != 0
                        {
                            goto_3!(this, done, converted);
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Overflow.
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float32, f32>::from_op_index(arg), ConstOrV::<Float32, f32>::from_op_index(arg)), BranchHint::None), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // Not NaN.
                                        {
                                            let mut state = rt::room!(
                                                ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer
                                            );
                                            let mut iteration: i32 = 0;
                                            let mut bound = false as i32;
                                            while iteration < 3 {
                                                if iteration == 2 {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                } else if iteration == 0
                                                    && {
                                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float32, f32>::from_op_index(arg), ConstOrV::<Float32, f32>::new(0.0)), BranchHint::None), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    // Negative arg.
                                                    goto_3!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), i32::MIN));
                                                } else if iteration == 1
                                                    && {
                                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    // Positive arg.
                                                    goto_3!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), i32::MAX));
                                                }
                                                if bound != 0 {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                }
                                                bound = false as i32;
                                                iteration += 1;
                                            }
                                        }
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // NaN.
                                        goto_3!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), 0));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                    LabelBase<false, Word32>,
                    TupleBoolV<V<Word32>>,
                    List1ReducerBase,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    done,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .1;
                result.base
            }
            EXPR_I32_U_CONVERT_SAT_F32 => {
                let truncated =
                    V::<Float32>::from_op_index(Self::un_op_impl(this, EXPR_F32_TRUNC, arg, WASM_F32.to_value_type()));
                let converted = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_float32_to_uint32_overflow_undefined::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float32, f32>::from_v(truncated));
                let converted_back =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_float32(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(converted),
                    );
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct_assembler::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                        SelectLoweringReducer<
                            DataViewLoweringReducer<
                                VariableReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                >,
                            >,
                        >,
                    >(
                        (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound =
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_equal(
                                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >,
                                            )),
                                            ConstOrV::<Float32, f32>::from_v(truncated),
                                            ConstOrV::<Float32, f32>::from_v(converted_back),
                                        ),
                                        BranchHint::True,
                                    ),
                                    &raw mut state,
                                ) as i32;
                            bound
                        } != 0
                        {
                            goto_3!(this, done, converted);
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Overflow.
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float32, f32>::from_op_index(arg), ConstOrV::<Float32, f32>::from_op_index(arg)), BranchHint::None), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // Not NaN.
                                        {
                                            let mut state = rt::room!(
                                                ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer
                                            );
                                            let mut iteration: i32 = 0;
                                            let mut bound = false as i32;
                                            while iteration < 3 {
                                                if iteration == 2 {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                } else if iteration == 0
                                                    && {
                                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float32, f32>::from_op_index(arg), ConstOrV::<Float32, f32>::new(0.0)), BranchHint::None), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    // Negative arg.
                                                    goto_3!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), 0));
                                                } else if iteration == 1
                                                    && {
                                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    // Positive arg.
                                                    goto_3!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), u32::MAX));
                                                }
                                                if bound != 0 {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                }
                                                bound = false as i32;
                                                iteration += 1;
                                            }
                                        }
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // NaN.
                                        goto_3!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), 0));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                    LabelBase<false, Word32>,
                    TupleBoolV<V<Word32>>,
                    List1ReducerBase,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    done,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .1;
                result.base
            }
            EXPR_I32_S_CONVERT_SAT_F64 => {
                let truncated =
                    V::<Float64>::from_op_index(Self::un_op_impl(this, EXPR_F64_TRUNC, arg, WASM_F64.to_value_type()));
                let converted = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_float64_to_int32_overflow_undefined_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float64, f64>::from_v(truncated));
                let converted_back =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_float64(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(converted),
                    );
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct_assembler::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                        SelectLoweringReducer<
                            DataViewLoweringReducer<
                                VariableReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                >,
                            >,
                        >,
                    >(
                        (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound =
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_equal(
                                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >,
                                            )),
                                            ConstOrV::<Float64, f64>::from_v(truncated),
                                            ConstOrV::<Float64, f64>::from_v(converted_back),
                                        ),
                                        BranchHint::True,
                                    ),
                                    &raw mut state,
                                ) as i32;
                            bound
                        } != 0
                        {
                            goto_3!(this, done, converted);
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Overflow.
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float64, f64>::from_op_index(arg), ConstOrV::<Float64, f64>::from_op_index(arg)), BranchHint::None), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // Not NaN.
                                        {
                                            let mut state = rt::room!(
                                                ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer
                                            );
                                            let mut iteration: i32 = 0;
                                            let mut bound = false as i32;
                                            while iteration < 3 {
                                                if iteration == 2 {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                } else if iteration == 0
                                                    && {
                                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float64, f64>::from_op_index(arg), ConstOrV::<Float64, f64>::new(0.0)), BranchHint::None), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    // Negative arg.
                                                    goto_3!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), i32::MIN));
                                                } else if iteration == 1
                                                    && {
                                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    // Positive arg.
                                                    goto_3!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), i32::MAX));
                                                }
                                                if bound != 0 {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                }
                                                bound = false as i32;
                                                iteration += 1;
                                            }
                                        }
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // NaN.
                                        goto_3!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), 0));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                    LabelBase<false, Word32>,
                    TupleBoolV<V<Word32>>,
                    List1ReducerBase,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    done,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .1;
                result.base
            }
            EXPR_I32_U_CONVERT_SAT_F64 => {
                let truncated =
                    V::<Float64>::from_op_index(Self::un_op_impl(this, EXPR_F64_TRUNC, arg, WASM_F64.to_value_type()));
                let converted = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_float64_to_uint32_overflow_undefined::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float64, f64>::from_v(truncated));
                let converted_back =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_float64(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(converted),
                    );
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct_assembler::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                        SelectLoweringReducer<
                            DataViewLoweringReducer<
                                VariableReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                >,
                            >,
                        >,
                    >(
                        (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound =
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_equal(
                                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >,
                                            )),
                                            ConstOrV::<Float64, f64>::from_v(truncated),
                                            ConstOrV::<Float64, f64>::from_v(converted_back),
                                        ),
                                        BranchHint::True,
                                    ),
                                    &raw mut state,
                                ) as i32;
                            bound
                        } != 0
                        {
                            goto_3!(this, done, converted);
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Overflow.
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float64, f64>::from_op_index(arg), ConstOrV::<Float64, f64>::from_op_index(arg)), BranchHint::None), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // Not NaN.
                                        {
                                            let mut state = rt::room!(
                                                ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer
                                            );
                                            let mut iteration: i32 = 0;
                                            let mut bound = false as i32;
                                            while iteration < 3 {
                                                if iteration == 2 {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                } else if iteration == 0
                                                    && {
                                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float64, f64>::from_op_index(arg), ConstOrV::<Float64, f64>::new(0.0)), BranchHint::None), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    // Negative arg.
                                                    goto_3!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), 0));
                                                } else if iteration == 1
                                                    && {
                                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    // Positive arg.
                                                    goto_3!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), u32::MAX));
                                                }
                                                if bound != 0 {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                }
                                                bound = false as i32;
                                                iteration += 1;
                                            }
                                        }
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // NaN.
                                        goto_3!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), 0));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                    LabelBase<false, Word32>,
                    TupleBoolV<V<Word32>>,
                    List1ReducerBase,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    done,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .1;
                result.base
            }
            EXPR_I64_S_CONVERT_SAT_F32 => {
                let converted =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::try_truncate_float32_to_int64::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        V::<Float32>::from_op_index(arg),
                    );
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct_assembler::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                        SelectLoweringReducer<
                            DataViewLoweringReducer<
                                VariableReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                >,
                            >,
                        >,
                    >(
                        (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                if SupportedOperations::sat_conversion_is_safe() {
                    return AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection_word_with_bits::<
                        Tuple<Word64, Word32>,
                        0,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        converted,
                    )
                    .base;
                }
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound =
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection::<
                                            Tuple<Word64, Word32>,
                                            1,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >,
                                            )),
                                            converted,
                                        ),
                                        BranchHint::True,
                                    ),
                                    &raw mut state,
                                ) as i32;
                            bound
                        } != 0
                        {
                            goto_4!(
                                this,
                                done,
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection_word_with_bits::<
                                    Tuple<Word64, Word32>,
                                    0,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >
                                    )),
                                    converted
                                )
                            );
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Overflow.
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float32, f32>::from_op_index(arg), ConstOrV::<Float32, f32>::from_op_index(arg)), BranchHint::None), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // Not NaN.
                                        {
                                            let mut state = rt::room!(
                                                ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer
                                            );
                                            let mut iteration: i32 = 0;
                                            let mut bound = false as i32;
                                            while iteration < 3 {
                                                if iteration == 2 {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                } else if iteration == 0
                                                    && {
                                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float32, f32>::from_op_index(arg), ConstOrV::<Float32, f32>::new(0.0)), BranchHint::None), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    // Negative arg.
                                                    goto_4!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_constant_isize::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), isize::MIN));
                                                } else if iteration == 1
                                                    && {
                                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    // Positive arg.
                                                    goto_4!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_constant_isize::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), isize::MAX));
                                                }
                                                if bound != 0 {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                }
                                                bound = false as i32;
                                                iteration += 1;
                                            }
                                        }
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // NaN.
                                        goto_4!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_constant_isize::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), 0));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                    LabelBase<false, Word64>,
                    TupleBoolV<V<Word64>>,
                    List1ReducerBase,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    done,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .1;
                result.base
            }
            EXPR_I64_U_CONVERT_SAT_F32 => {
                let converted =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::try_truncate_float32_to_uint64::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        V::<Float32>::from_op_index(arg),
                    );
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct_assembler::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                        SelectLoweringReducer<
                            DataViewLoweringReducer<
                                VariableReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                >,
                            >,
                        >,
                    >(
                        (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                if SupportedOperations::sat_conversion_is_safe() {
                    return AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection_word_with_bits::<
                        Tuple<Word64, Word32>,
                        0,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        converted,
                    )
                    .base;
                }
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound =
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection::<
                                            Tuple<Word64, Word32>,
                                            1,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >,
                                            )),
                                            converted,
                                        ),
                                        BranchHint::True,
                                    ),
                                    &raw mut state,
                                ) as i32;
                            bound
                        } != 0
                        {
                            goto_4!(
                                this,
                                done,
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection_word_with_bits::<
                                    Tuple<Word64, Word32>,
                                    0,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >
                                    )),
                                    converted
                                )
                            );
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Overflow.
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float32, f32>::from_op_index(arg), ConstOrV::<Float32, f32>::from_op_index(arg)), BranchHint::None), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // Not NaN.
                                        {
                                            let mut state = rt::room!(
                                                ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer
                                            );
                                            let mut iteration: i32 = 0;
                                            let mut bound = false as i32;
                                            while iteration < 3 {
                                                if iteration == 2 {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                } else if iteration == 0
                                                    && {
                                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float32, f32>::from_op_index(arg), ConstOrV::<Float32, f32>::new(0.0)), BranchHint::None), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    // Negative arg.
                                                    goto_4!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_constant_isize::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), 0));
                                                } else if iteration == 1
                                                    && {
                                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    // Positive arg.
                                                    goto_4!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_constant_2::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), usize::MAX));
                                                }
                                                if bound != 0 {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                }
                                                bound = false as i32;
                                                iteration += 1;
                                            }
                                        }
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // NaN.
                                        goto_4!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_constant_isize::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), 0));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                    LabelBase<false, Word64>,
                    TupleBoolV<V<Word64>>,
                    List1ReducerBase,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    done,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .1;
                result.base
            }
            EXPR_I64_S_CONVERT_SAT_F64 => {
                let converted =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::try_truncate_float64_to_int64::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        V::<Float64>::from_op_index(arg),
                    );
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct_assembler::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                        SelectLoweringReducer<
                            DataViewLoweringReducer<
                                VariableReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                >,
                            >,
                        >,
                    >(
                        (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                if SupportedOperations::sat_conversion_is_safe() {
                    return AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection_word_with_bits::<
                        Tuple<Word64, Word32>,
                        0,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        converted,
                    )
                    .base;
                }
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound =
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection::<
                                            Tuple<Word64, Word32>,
                                            1,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >,
                                            )),
                                            converted,
                                        ),
                                        BranchHint::True,
                                    ),
                                    &raw mut state,
                                ) as i32;
                            bound
                        } != 0
                        {
                            goto_4!(
                                this,
                                done,
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection_word_with_bits::<
                                    Tuple<Word64, Word32>,
                                    0,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >
                                    )),
                                    converted
                                )
                            );
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Overflow.
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float64, f64>::from_op_index(arg), ConstOrV::<Float64, f64>::from_op_index(arg)), BranchHint::None), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // Not NaN.
                                        {
                                            let mut state = rt::room!(
                                                ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer
                                            );
                                            let mut iteration: i32 = 0;
                                            let mut bound = false as i32;
                                            while iteration < 3 {
                                                if iteration == 2 {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                } else if iteration == 0
                                                    && {
                                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float64, f64>::from_op_index(arg), ConstOrV::<Float64, f64>::new(0.0)), BranchHint::None), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    // Negative arg.
                                                    goto_4!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_constant_isize::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), isize::MIN));
                                                } else if iteration == 1
                                                    && {
                                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    // Positive arg.
                                                    goto_4!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_constant_isize::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), isize::MAX));
                                                }
                                                if bound != 0 {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                }
                                                bound = false as i32;
                                                iteration += 1;
                                            }
                                        }
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // NaN.
                                        goto_4!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_constant_isize::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), 0));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                    LabelBase<false, Word64>,
                    TupleBoolV<V<Word64>>,
                    List1ReducerBase,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    done,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .1;
                result.base
            }
            EXPR_I64_U_CONVERT_SAT_F64 => {
                let converted =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::try_truncate_float64_to_uint64::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        V::<Float64>::from_op_index(arg),
                    );
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct_assembler::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                        SelectLoweringReducer<
                            DataViewLoweringReducer<
                                VariableReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                >,
                            >,
                        >,
                    >(
                        (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                if SupportedOperations::sat_conversion_is_safe() {
                    return AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection_word_with_bits::<
                        Tuple<Word64, Word32>,
                        0,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        converted,
                    )
                    .base;
                }
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound =
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection::<
                                            Tuple<Word64, Word32>,
                                            1,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >,
                                            )),
                                            converted,
                                        ),
                                        BranchHint::True,
                                    ),
                                    &raw mut state,
                                ) as i32;
                            bound
                        } != 0
                        {
                            goto_4!(
                                this,
                                done,
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::projection_word_with_bits::<
                                    Tuple<Word64, Word32>,
                                    0,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >
                                    )),
                                    converted
                                )
                            );
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Overflow.
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float64, f64>::from_op_index(arg), ConstOrV::<Float64, f64>::from_op_index(arg)), BranchHint::None), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // Not NaN.
                                        {
                                            let mut state = rt::room!(
                                                ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer
                                            );
                                            let mut iteration: i32 = 0;
                                            let mut bound = false as i32;
                                            while iteration < 3 {
                                                if iteration == 2 {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                } else if iteration == 0
                                                    && {
                                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Float64, f64>::from_op_index(arg), ConstOrV::<Float64, f64>::new(0.0)), BranchHint::None), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    // Negative arg.
                                                    goto_4!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_constant_isize::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), 0));
                                                } else if iteration == 1
                                                    && {
                                                        bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    // Positive arg.
                                                    goto_4!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_constant_2::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), usize::MAX));
                                                }
                                                if bound != 0 {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                }
                                                bound = false as i32;
                                                iteration += 1;
                                            }
                                        }
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // NaN.
                                        goto_4!(this, done, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_constant_isize::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), 0));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                    LabelBase<false, Word64>,
                    TupleBoolV<V<Word64>>,
                    List1ReducerBase,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    done,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .1;
                result.base
            }
            EXPR_F32_CONVERT_F64 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_float64_to_float32(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_op_index(arg),
                )
                .base
            }
            EXPR_F64_CONVERT_F32 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_float32_to_float64(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float32, f32>::from_op_index(arg),
                )
                .base
            }
            EXPR_F32_REINTERPRET_I32 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_word32_to_float32(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base
            }
            EXPR_I32_REINTERPRET_F32 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_float32_to_word32::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float32, f32>::from_op_index(arg),
                )
                .base
            }
            EXPR_I32_CLZ => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_count_leading_zeros::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base
            }
            EXPR_I32_CTZ => {
                if SupportedOperations::word32_ctz() {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_count_trailing_zeros::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_op_index(arg),
                    )
                    .base
                } else {
                    // TODO(14108): Use reverse_bits if supported.
                    let mut sig = rt::room!(FixedSizeSignature<MachineType, 1, 1, 2>);
                    {
                        let mut t = rt::room!(FixedSizeSignature<MachineType, 1, 0, 1>);
                        FixedSizeSignature0::<MachineType>::returns(&raw mut t, MachineType::Uint32());
                        FixedSizeSignature::<MachineType, 1, 0, 1>::params(
                            &raw mut sig,
                            &raw mut t,
                            MachineType::Uint32(),
                        );
                    }
                    WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::call_c(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        &raw mut sig as *const MachineSignature,
                        ExternalReference::wasm_word32_ctz(),
                        arg,
                    )
                }
            }
            EXPR_I32_POPCNT => {
                if SupportedOperations::word32_popcnt() {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_pop_count::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_op_index(arg),
                    )
                    .base
                } else {
                    let mut sig = rt::room!(FixedSizeSignature<MachineType, 1, 1, 2>);
                    {
                        let mut t = rt::room!(FixedSizeSignature<MachineType, 1, 0, 1>);
                        FixedSizeSignature0::<MachineType>::returns(&raw mut t, MachineType::Uint32());
                        FixedSizeSignature::<MachineType, 1, 0, 1>::params(
                            &raw mut sig,
                            &raw mut t,
                            MachineType::Uint32(),
                        );
                    }
                    WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::call_c(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        &raw mut sig as *const MachineSignature,
                        ExternalReference::wasm_word32_popcnt(),
                        arg,
                    )
                }
            }
            EXPR_F32_FLOOR => {
                if SupportedOperations::float32_round_down() {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_round_down::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Float32, f32>::from_op_index(arg),
                    )
                    .base
                } else {
                    Self::call_c_stack_slot_to_stack_slot_op_index(
                        this,
                        arg,
                        ExternalReference::wasm_f32_floor(),
                        MemoryRepresentation::float32(),
                    )
                }
            }
            EXPR_F32_CEIL => {
                if SupportedOperations::float32_round_up() {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_round_up::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Float32, f32>::from_op_index(arg),
                    )
                    .base
                } else {
                    Self::call_c_stack_slot_to_stack_slot_op_index(
                        this,
                        arg,
                        ExternalReference::wasm_f32_ceil(),
                        MemoryRepresentation::float32(),
                    )
                }
            }
            EXPR_F32_TRUNC => {
                if SupportedOperations::float32_round_to_zero() {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_round_to_zero::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Float32, f32>::from_op_index(arg),
                    )
                    .base
                } else {
                    Self::call_c_stack_slot_to_stack_slot_op_index(
                        this,
                        arg,
                        ExternalReference::wasm_f32_trunc(),
                        MemoryRepresentation::float32(),
                    )
                }
            }
            EXPR_F32_NEAREST_INT => {
                if SupportedOperations::float32_round_ties_even() {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_round_ties_even::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Float32, f32>::from_op_index(arg),
                    )
                    .base
                } else {
                    Self::call_c_stack_slot_to_stack_slot_op_index(
                        this,
                        arg,
                        ExternalReference::wasm_f32_nearest_int(),
                        MemoryRepresentation::float32(),
                    )
                }
            }
            EXPR_F64_FLOOR => {
                if SupportedOperations::float64_round_down() {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_round_down::<(), ()>(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Float64, f64>::from_op_index(arg),
                    )
                    .base
                } else {
                    Self::call_c_stack_slot_to_stack_slot_op_index(
                        this,
                        arg,
                        ExternalReference::wasm_f64_floor(),
                        MemoryRepresentation::float64(),
                    )
                }
            }
            EXPR_F64_CEIL => {
                if SupportedOperations::float64_round_up() {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_round_up::<
                        (),
                        (),
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Float64, f64>::from_op_index(arg),
                    )
                    .base
                } else {
                    Self::call_c_stack_slot_to_stack_slot_op_index(
                        this,
                        arg,
                        ExternalReference::wasm_f64_ceil(),
                        MemoryRepresentation::float64(),
                    )
                }
            }
            EXPR_F64_TRUNC => {
                if SupportedOperations::float64_round_to_zero() {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_round_to_zero::<(), ()>(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Float64, f64>::from_op_index(arg),
                    )
                    .base
                } else {
                    Self::call_c_stack_slot_to_stack_slot_op_index(
                        this,
                        arg,
                        ExternalReference::wasm_f64_trunc(),
                        MemoryRepresentation::float64(),
                    )
                }
            }
            EXPR_F64_NEAREST_INT => {
                if SupportedOperations::float64_round_ties_even() {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_round_ties_even::<
                        (),
                        (),
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Float64, f64>::from_op_index(arg),
                    )
                    .base
                } else {
                    Self::call_c_stack_slot_to_stack_slot_op_index(
                        this,
                        arg,
                        ExternalReference::wasm_f64_nearest_int(),
                        MemoryRepresentation::float64(),
                    )
                }
            }
            EXPR_I32_CONVERT_I64 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(arg),
                )
                .base
            }
            EXPR_I64_S_CONVERT_I32 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_int64(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base
            }
            EXPR_I64_U_CONVERT_I32 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_uint64(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base
            }
            EXPR_F64_REINTERPRET_I64 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_word64_to_float64::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(arg),
                )
                .base
            }
            EXPR_I64_REINTERPRET_F64 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_float64_to_word64(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_op_index(arg),
                )
                .base
            }
            EXPR_I64_CLZ => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_count_leading_zeros::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(arg),
                )
                .base
            }
            EXPR_I64_CTZ => {
                if SupportedOperations::word64_ctz() || (!is64() && SupportedOperations::word32_ctz()) {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_count_trailing_zeros::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word64, usize>::from_op_index(arg),
                    )
                    .base
                } else if is64() {
                    // TODO(14108): Use reverse_bits if supported.
                    let mut sig = rt::room!(FixedSizeSignature<MachineType, 1, 1, 2>);
                    {
                        let mut t = rt::room!(FixedSizeSignature<MachineType, 1, 0, 1>);
                        FixedSizeSignature0::<MachineType>::returns(&raw mut t, MachineType::Uint32());
                        FixedSizeSignature::<MachineType, 1, 0, 1>::params(
                            &raw mut sig,
                            &raw mut t,
                            MachineType::Uint64(),
                        );
                    }
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_uint64(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_op_index(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::call_c(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            &raw mut sig as *const MachineSignature,
                            ExternalReference::wasm_word64_ctz(),
                            arg,
                        )),
                    )
                    .base
                } else {
                    // lower_word == 0 ? 32 + CTZ32(upper_word) : CTZ32(lower_word);
                    let upper_word =
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word64, usize>::from_v(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_shift_right_logical(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConstOrV::<Word64, usize>::from_op_index(arg),
                                    ConstOrV::<Word32, u32>::new(32),
                                ),
                            ),
                        )
                        .base;
                    let lower_word =
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word64, usize>::from_op_index(arg),
                        )
                        .base;
                    let mut sig = rt::room!(FixedSizeSignature<MachineType, 1, 1, 2>);
                    {
                        let mut t = rt::room!(FixedSizeSignature<MachineType, 1, 0, 1>);
                        FixedSizeSignature0::<MachineType>::returns(&raw mut t, MachineType::Uint32());
                        FixedSizeSignature::<MachineType, 1, 0, 1>::params(
                            &raw mut sig,
                            &raw mut t,
                            MachineType::Uint32(),
                        );
                    }
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct_assembler::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                            SelectLoweringReducer<
                                DataViewLoweringReducer<
                                    VariableReducer<
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                        >,
                                    >,
                                >,
                            >,
                        >(
                            (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    &raw mut state,
                                );
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_op_index(lower_word), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                goto_3!(
                                    this,
                                    done,
                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add(
                                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >
                                        )),
                                        ConstOrV::<Word32, u32>::from_op_index(WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >::call_c(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >,
                                            &raw mut sig as *const MachineSignature,
                                            ExternalReference::wasm_word32_ctz(),
                                            upper_word
                                        )),
                                        ConstOrV::<Word32, u32>::new(32)
                                    )
                                );
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto::<
                                    LabelBase<false, Word32>,
                                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                                    TupleV<V<Word32>>,
                                    TupleConstOrV<ConstOrV<Word32, u32>>,
                                    (),
                                    List1ReducerBase,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    done,
                                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_op_index(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::call_c(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                        &raw mut sig as *const MachineSignature,
                                        ExternalReference::wasm_word32_ctz(),
                                        lower_word,
                                    )),
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let result =
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                            LabelBase<false, Word32>,
                            TupleBoolV<V<Word32>>,
                            List1ReducerBase,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_uint64(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(result),
                    )
                    .base
                }
            }
            EXPR_I64_POPCNT => {
                if SupportedOperations::word64_popcnt() || (!is64() && SupportedOperations::word32_popcnt()) {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_pop_count::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word64, usize>::from_op_index(arg),
                    )
                    .base
                } else if is64() {
                    // Call wasm_word64_popcnt.
                    let mut sig = rt::room!(FixedSizeSignature<MachineType, 1, 1, 2>);
                    {
                        let mut t = rt::room!(FixedSizeSignature<MachineType, 1, 0, 1>);
                        FixedSizeSignature0::<MachineType>::returns(&raw mut t, MachineType::Uint32());
                        FixedSizeSignature::<MachineType, 1, 0, 1>::params(
                            &raw mut sig,
                            &raw mut t,
                            MachineType::Uint64(),
                        );
                    }
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_uint64(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_op_index(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::call_c(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            &raw mut sig as *const MachineSignature,
                            ExternalReference::wasm_word64_popcnt(),
                            arg,
                        )),
                    )
                    .base
                } else {
                    // Emit two calls to wasm_word32_popcnt.
                    let upper_word =
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word64, usize>::from_v(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_shift_right_logical(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConstOrV::<Word64, usize>::from_op_index(arg),
                                    ConstOrV::<Word32, u32>::new(32),
                                ),
                            ),
                        )
                        .base;
                    let lower_word =
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word64, usize>::from_op_index(arg),
                        )
                        .base;
                    let mut sig = rt::room!(FixedSizeSignature<MachineType, 1, 1, 2>);
                    {
                        let mut t = rt::room!(FixedSizeSignature<MachineType, 1, 0, 1>);
                        FixedSizeSignature0::<MachineType>::returns(&raw mut t, MachineType::Uint32());
                        FixedSizeSignature::<MachineType, 1, 0, 1>::params(
                            &raw mut sig,
                            &raw mut t,
                            MachineType::Uint32(),
                        );
                    }
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_uint64(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                ConstOrV::<Word32, u32>::from_op_index(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::call_c(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                    &raw mut sig as *const MachineSignature,
                                    ExternalReference::wasm_word32_popcnt(),
                                    lower_word,
                                )),
                                ConstOrV::<Word32, u32>::from_op_index(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::call_c(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                    &raw mut sig as *const MachineSignature,
                                    ExternalReference::wasm_word32_popcnt(),
                                    upper_word,
                                )),
                            ),
                        ),
                    )
                    .base
                }
            }
            EXPR_I64_EQZ => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(arg),
                    ConstOrV::<Word64, usize>::new(0),
                )
                .base
            }
            EXPR_F32_S_CONVERT_I64 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int64_to_float32::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(arg),
                )
                .base
            }
            EXPR_F32_U_CONVERT_I64 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint64_to_float32(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(arg),
                )
                .base
            }
            EXPR_F64_S_CONVERT_I64 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int64_to_float64(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(arg),
                )
                .base
            }
            EXPR_F64_U_CONVERT_I64 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint64_to_float64(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(arg),
                )
                .base
            }
            EXPR_I32_S_EXTEND_I8 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_sign_extend8::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base
            }
            EXPR_I32_S_EXTEND_I16 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_sign_extend16::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base
            }
            EXPR_I64_S_EXTEND_I8 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_sign_extend8::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(arg),
                )
                .base
            }
            EXPR_I64_S_EXTEND_I16 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_sign_extend16::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(arg),
                )
                .base
            }
            EXPR_I64_S_EXTEND_I32 => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_int64(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word64, usize>::from_op_index(arg),
                        ),
                    ),
                )
                .base
            }
            EXPR_REF_IS_NULL => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_null(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    V::<Object>::from_op_index(arg),
                    input_type,
                )
                .base
            }
            EXPR_REF_AS_NON_NULL => {
                // We abuse ref.as_non_null, which isn't otherwise used in this switch,
                // as a sentinel for the negation of ref.is_null.
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::is_null(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            V::<Object>::from_op_index(arg),
                            input_type,
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(0),
                )
                .base
            }
            EXPR_ANY_CONVERT_EXTERN => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::any_convert_extern::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    V::<Object>::from_op_index(arg),
                    input_type.base.is_shared(),
                    input_type.base.is_nullable(),
                )
                .base
            }
            EXPR_EXTERN_CONVERT_ANY => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::extern_convert_any::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    V::<Object>::from_op_index(arg),
                    input_type.base.is_nullable(),
                )
                .base
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn bin_op_impl(this: *mut Self, opcode: WasmOpcode, lhs: OpIndex, rhs: OpIndex) -> OpIndex {
        match opcode {
            EXPR_I32_ADD => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I32_SUB => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_sub(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I32_MUL => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_mul(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I32_DIV_S => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_op_index(rhs),
                            ConstOrV::<Word32, u32>::new(0),
                        ),
                    ),
                    trap_id::TRAP_DIV_BY_ZERO,
                );
                let unrepresentable_condition =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                ConstOrV::<Word32, u32>::from_op_index(rhs),
                                ConstOrV::<Word32, u32>::new(u32::MAX),
                            ),
                        ),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                ConstOrV::<Word32, u32>::from_op_index(lhs),
                                ConstOrV::<Word32, u32>::new(MIN_INT as u32),
                            ),
                        ),
                    );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(unrepresentable_condition),
                    trap_id::TRAP_DIV_UNREPRESENTABLE,
                );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int32_div(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I32_DIV_U => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_op_index(rhs),
                            ConstOrV::<Word32, u32>::new(0),
                        ),
                    ),
                    trap_id::TRAP_DIV_BY_ZERO,
                );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_div(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I32_REM_S => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_op_index(rhs),
                            ConstOrV::<Word32, u32>::new(0),
                        ),
                    ),
                    trap_id::TRAP_REM_BY_ZERO,
                );
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct_assembler::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                        SelectLoweringReducer<
                            DataViewLoweringReducer<
                                VariableReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                >,
                            >,
                        >,
                    >(
                        (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound =
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >,
                                            )),
                                            ConstOrV::<Word32, u32>::from_op_index(rhs),
                                            ConstOrV::<Word32, u32>::new(u32::MAX),
                                        ),
                                        BranchHint::False,
                                    ),
                                    &raw mut state,
                                ) as i32;
                            bound
                        } != 0
                        {
                            goto_3!(
                                this,
                                done,
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >
                                    )),
                                    0
                                )
                            );
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            goto_3!(
                                this,
                                done,
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int32_mod(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >
                                    )),
                                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                                    ConstOrV::<Word32, u32>::from_op_index(rhs)
                                )
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                    LabelBase<false, Word32>,
                    TupleBoolV<V<Word32>>,
                    List1ReducerBase,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    done,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .1;
                result.base
            }
            EXPR_I32_REM_U => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_op_index(rhs),
                            ConstOrV::<Word32, u32>::new(0),
                        ),
                    ),
                    trap_id::TRAP_REM_BY_ZERO,
                );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_mod(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I32_AND => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I32_IOR => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_or(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I32_XOR => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_xor(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I32_SHL => {
                // If possible, the bitwise-and gets optimized away later.
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_shift_left(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_op_index(rhs),
                            ConstOrV::<Word32, u32>::new(0x1f),
                        ),
                    ),
                )
                .base
            }
            EXPR_I32_SHR_S => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_shift_right_arithmetic_2::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_op_index(rhs),
                            ConstOrV::<Word32, u32>::new(0x1f),
                        ),
                    ),
                )
                .base
            }
            EXPR_I32_SHR_U => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_shift_right_logical_2(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_op_index(rhs),
                            ConstOrV::<Word32, u32>::new(0x1f),
                        ),
                    ),
                )
                .base
            }
            EXPR_I32_ROR => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_rotate_right::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_op_index(rhs),
                            ConstOrV::<Word32, u32>::new(0x1f),
                        ),
                    ),
                )
                .base
            }
            EXPR_I32_ROL => {
                if SupportedOperations::word32_rol() {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_rotate_left::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                ConstOrV::<Word32, u32>::from_op_index(rhs),
                                ConstOrV::<Word32, u32>::new(0x1f),
                            ),
                        ),
                    )
                    .base
                } else {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_rotate_right::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_sub(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                ConstOrV::<Word32, u32>::new(32),
                                ConstOrV::<Word32, u32>::from_v(
                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >,
                                        )),
                                        ConstOrV::<Word32, u32>::from_op_index(rhs),
                                        ConstOrV::<Word32, u32>::new(0x1f),
                                    ),
                                ),
                            ),
                        ),
                    )
                    .base
                }
            }
            EXPR_I32_EQ => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I32_NE => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_op_index(lhs),
                            ConstOrV::<Word32, u32>::from_op_index(rhs),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(0),
                )
                .base
            }
            EXPR_I32_LT_S => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I32_LE_S => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I32_LT_U => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I32_LE_U => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I32_GT_S => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                )
                .base
            }
            EXPR_I32_GE_S => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                )
                .base
            }
            EXPR_I32_GT_U => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                )
                .base
            }
            EXPR_I32_GE_U => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                )
                .base
            }
            EXPR_I64_ADD => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_add(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I64_SUB => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_sub(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I64_MUL => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_mul(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I64_DIV_S => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word64, usize>::from_op_index(rhs),
                            ConstOrV::<Word64, usize>::new(0),
                        ),
                    ),
                    trap_id::TRAP_DIV_BY_ZERO,
                );
                let unrepresentable_condition =
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_equal(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                ConstOrV::<Word64, usize>::from_op_index(rhs),
                                ConstOrV::<Word64, usize>::new(usize::MAX),
                            ),
                        ),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_equal(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                ConstOrV::<Word64, usize>::from_op_index(lhs),
                                ConstOrV::<Word64, usize>::new(isize::MIN as usize),
                            ),
                        ),
                    );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(unrepresentable_condition),
                    trap_id::TRAP_DIV_UNREPRESENTABLE,
                );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int64_div(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I64_DIV_U => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word64, usize>::from_op_index(rhs),
                            ConstOrV::<Word64, usize>::new(0),
                        ),
                    ),
                    trap_id::TRAP_DIV_BY_ZERO,
                );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint64_div(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I64_REM_S => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word64, usize>::from_op_index(rhs),
                            ConstOrV::<Word64, usize>::new(0),
                        ),
                    ),
                    trap_id::TRAP_REM_BY_ZERO,
                );
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct_assembler::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                        SelectLoweringReducer<
                            DataViewLoweringReducer<
                                VariableReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                >,
                            >,
                        >,
                    >(
                        (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound =
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_equal(
                                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >,
                                            )),
                                            ConstOrV::<Word64, usize>::from_op_index(rhs),
                                            ConstOrV::<Word64, usize>::new(usize::MAX),
                                        ),
                                        BranchHint::False,
                                    ),
                                    &raw mut state,
                                ) as i32;
                            bound
                        } != 0
                        {
                            goto_4!(
                                this,
                                done,
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_constant_isize::<
                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >
                                    )),
                                    0
                                )
                            );
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            goto_4!(
                                this,
                                done,
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int64_mod(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >
                                    )),
                                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                                    ConstOrV::<Word64, usize>::from_op_index(rhs)
                                )
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                    LabelBase<false, Word64>,
                    TupleBoolV<V<Word64>>,
                    List1ReducerBase,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    done,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .1;
                result.base
            }
            EXPR_I64_REM_U => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word64, usize>::from_op_index(rhs),
                            ConstOrV::<Word64, usize>::new(0),
                        ),
                    ),
                    trap_id::TRAP_REM_BY_ZERO,
                );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint64_mod(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I64_AND => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I64_IOR => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_bitwise_or(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I64_XOR => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_bitwise_xor(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I64_SHL => {
                // If possible, the bitwise-and gets optimized away later.
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_shift_left::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(0x3f),
                        ),
                    ),
                )
                .base
            }
            EXPR_I64_SHR_S => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_shift_right_arithmetic(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(0x3f),
                        ),
                    ),
                )
                .base
            }
            EXPR_I64_SHR_U => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_shift_right_logical(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(0x3f),
                        ),
                    ),
                )
                .base
            }
            EXPR_I64_ROR => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_rotate_right::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(0x3f),
                        ),
                    ),
                )
                .base
            }
            EXPR_I64_ROL => {
                if SupportedOperations::word64_rol() {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_rotate_left::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word64, usize>::from_op_index(lhs), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word64, usize>::from_op_index(rhs))), ConstOrV::<Word32, u32>::new(0x3f)))).base
                } else {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_rotate_right::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word64, usize>::from_op_index(lhs), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_sub(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::new(64), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word64, usize>::from_op_index(rhs))))), ConstOrV::<Word32, u32>::new(0x3f)))).base
                }
            }
            EXPR_I64_EQ => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I64_NE => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word64, usize>::from_op_index(lhs),
                            ConstOrV::<Word64, usize>::from_op_index(rhs),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(0),
                )
                .base
            }
            EXPR_I64_LT_S => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int64_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I64_LE_S => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int64_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I64_LT_U => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint64_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I64_LE_U => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint64_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
                .base
            }
            EXPR_I64_GT_S => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int64_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                )
                .base
            }
            EXPR_I64_GE_S => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int64_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                )
                .base
            }
            EXPR_I64_GT_U => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint64_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                )
                .base
            }
            EXPR_I64_GE_U => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint64_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                )
                .base
            }
            EXPR_F32_COPY_SIGN => {
                let lhs_without_sign = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_float32_to_word32::<
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Float32, f32>::from_op_index(lhs),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(0x7fffffff),
                );
                let rhs_sign = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_float32_to_word32::<
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Float32, f32>::from_op_index(rhs),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(0x80000000),
                );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_word32_to_float32(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_or(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(lhs_without_sign),
                            ConstOrV::<Word32, u32>::from_v(rhs_sign),
                        ),
                    ),
                )
                .base
            }
            EXPR_F32_ADD => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_add::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F32_SUB => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_sub::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F32_MUL => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_mul::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F32_DIV => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_div::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F32_EQ => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F32_NE => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Float32, f32>::from_op_index(lhs),
                            ConstOrV::<Float32, f32>::from_op_index(rhs),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(0),
                )
                .base
            }
            EXPR_F32_LT => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F32_LE => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F32_GT => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                )
                .base
            }
            EXPR_F32_GE => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                )
                .base
            }
            EXPR_F32_MIN => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_min::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F32_MAX => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float32_max::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F64_COPY_SIGN => {
                let lhs_without_sign = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_float64_to_word64(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Float64, f64>::from_op_index(lhs),
                        ),
                    ),
                    ConstOrV::<Word64, usize>::new(0x7fffffffffffffff),
                );
                let rhs_sign = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_float64_to_word64(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Float64, f64>::from_op_index(rhs),
                        ),
                    ),
                    ConstOrV::<Word64, usize>::new(0x8000000000000000),
                );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_word64_to_float64::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_bitwise_or(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word64, usize>::from_v(lhs_without_sign),
                            ConstOrV::<Word64, usize>::from_v(rhs_sign),
                        ),
                    ),
                )
                .base
            }
            EXPR_F64_ADD => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_add::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F64_SUB => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_sub::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F64_MUL => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_mul::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F64_DIV => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_div::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F64_EQ => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F64_NE => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Float64, f64>::from_op_index(lhs),
                            ConstOrV::<Float64, f64>::from_op_index(rhs),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(0),
                )
                .base
            }
            EXPR_F64_LT => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F64_LE => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F64_GT => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                )
                .base
            }
            EXPR_F64_GE => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                )
                .base
            }
            EXPR_F64_MIN => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_min::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                )
                .base
            }
            EXPR_F64_MAX => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::float64_max::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                )
                .base
            }
            EXPR_REF_EQ => {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    V::<MaybeObject>::from_op_index(lhs),
                    V::<MaybeObject>::from_op_index(rhs),
                )
                .base
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn bounds_check_mem(
        this: *mut Self,
        memory: *const WasmMemory,
        repr: MemoryRepresentation,
        index: OpIndex,
        offset: usize,
        enforce_bounds_check: EnforceBoundsCheck,
        alignment_check: AlignmentCheck,
    ) -> pair<V<Word64>, BoundsCheckResult> {
        // The function body decoder already validated that the access is not
        // statically OOB.
        let bounds_checks = (*memory).bounds_checks;
        // Convert the index to uintptr.
        // TODO(jkummerow): This should reuse memory_address_to_uint_ptr_or_oob_trap.
        let mut converted_index = V::<Word64>::from_op_index(index);
        if !WasmMemory::is_memory64(memory) {
            // Note: this doesn't just satisfy the compiler's internal consistency
            // checks, it's also load-bearing to prevent escaping from a compromised
            // sandbox (where in-sandbox corruption can cause the high word of
            // what's supposed to be an i32 to be non-zero).
            converted_index = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_uint_ptr(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                V::<Word32>::from_op_index(index),
            );
        } else if SYSTEM_POINTER_SIZE == INT32_SIZE {
            // Truncate index to 32-bit.
            converted_index = V::<Word64>::cast_if_needed::<Word32>(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_op_index(index),
                ),
            );
        }
        let align_mask = (repr.size_in_bytes() as i32 - 1) as usize;
        // Do alignment checks only for > 1 byte accesses (otherwise they trivially
        // pass).
        if *AlignmentCheck::to_bool(&raw const alignment_check) && align_mask != 0 {
            // TODO(14108): Optimize constant index as per wasm-compiler.cc.

            // Unlike regular memory accesses, atomic memory accesses should trap if
            // the effective offset is misaligned.
            // TODO(wasm): this addition is redundant with one inserted by
            // {mem_buffer}.
            let effective_offset = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConstOrV::<Word64, usize>::from_v(Self::mem_buffer(this, (*memory).index, offset)),
                ConstOrV::<Word64, usize>::from_v(converted_index),
            )
            .base;
            let cond = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word_ptr_to_word32(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word64, usize>::from_op_index(effective_offset),
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::int_ptr_constant(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                align_mask as isize,
                            ),
                        ),
                    ),
                ),
            );
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(cond),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                0,
                            ),
                        ),
                    ),
                ),
                trap_id::TRAP_UNALIGNED_ACCESS,
            );
        }
        // If no bounds checks should be performed (for testing), just return the
        // converted index and assume it to be in-bounds.
        if matches!(bounds_checks, BoundsCheckStrategy::NoBoundsChecks) {
            return pair::with_u1(converted_index, BoundsCheckResult::InBounds);
        }
        if WasmMemory::is_memory64(memory) && SYSTEM_POINTER_SIZE == INT32_SIZE {
            // In memory64 mode on 32-bit systems, the upper 32 bits need to be zero
            // to succeed the bounds check.
            let high_word = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::truncate_word64_to_word32(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_shift_right_logical(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word64, usize>::from_op_index(index),
                        ConstOrV::<Word32, u32>::new(32),
                    ),
                ),
            );
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConstOrV::<Word32, u32>::from_v(high_word),
                trap_id::TRAP_MEM_OUT_OF_BOUNDS,
            );
        }
        let end_offset = offset.wrapping_add(repr.size_in_bytes() as usize).wrapping_sub(1);
        // The index can be invalid if we are generating unreachable operations.
        if end_offset <= (*memory).min_memory_size
            && index.valid()
            && Operation::is::<{ OPERATION_T_OPCODE as u8 }>(Graph::get_mut(
                AssemblerDataViewLoweringReducerVariableReducer::output_graph(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                index,
            ))
        {
            let constant_index_op = Operation::cast_mut::<ConstantOp>(Graph::get_mut(
                AssemblerDataViewLoweringReducerVariableReducer::output_graph(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                index,
            ));
            let constant_index: usize = if WasmMemory::is_memory64(memory) {
                ConstantOp::word64(constant_index_op)
            } else {
                ConstantOp::word32(constant_index_op) as usize
            };
            if constant_index < (*memory).min_memory_size.wrapping_sub(end_offset) {
                return pair::with_u1(converted_index, BoundsCheckResult::InBounds);
            }
        }
        if matches!(bounds_checks, BoundsCheckStrategy::TrapHandler)
            && strong_alias::eq::<EnforceBoundsCheckTag>(enforce_bounds_check, CAN_OMIT_BOUNDS_CHECK)
        {
            if WasmMemory::is_memory64(memory) {
                // Bounds check `index` against `MAX_MEMORY64_SIZE - end_offset`, such
                // that at runtime `index + end_offset` will be within
                // `MAX_MEMORY64_SIZE`, where the trap handler can handle out-of-bound
                // accesses.
                let effective_size = MAX_MEMORY64_SIZE.wrapping_sub(end_offset);
                let cond = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint64_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(V::<Word64>::cast_if_needed::<Word64>(converted_index)),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_constant_2::<
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            effective_size,
                        ),
                    ),
                );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(cond),
                    trap_id::TRAP_MEM_OUT_OF_BOUNDS,
                );
            }
            return pair::with_u1(converted_index, BoundsCheckResult::TrapHandler);
        }
        let memory_size = Self::mem_size(this, (*memory).index);
        if end_offset > (*memory).min_memory_size {
            // The end offset is larger than the smallest memory.
            // Dynamically check the end offset against the dynamic memory size.
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint_ptr_less_than(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint_ptr_constant::<
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                end_offset,
                            ),
                        ),
                        ConstOrV::<Word64, usize>::from_v(memory_size),
                    ),
                ),
                trap_id::TRAP_MEM_OUT_OF_BOUNDS,
            );
        }
        // This produces a positive number since {end_offset <= min_size <=
        // mem_size}.
        let effective_size = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_sub(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word64, usize>::from_v(memory_size),
            ConstOrV::<Word64, usize>::new(end_offset),
        );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint_ptr_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(converted_index),
                    ConstOrV::<Word64, usize>::from_v(effective_size),
                ),
            ),
            trap_id::TRAP_MEM_OUT_OF_BOUNDS,
        );
        pair::with_u1(converted_index, BoundsCheckResult::DynamicallyChecked)
    }

    /// Returns the call target and the implicit argument (WasmTrustedInstanceData
    /// or WasmImportData) for an indirect call.
    #[inline]
    pub unsafe fn build_indirect_call_target_and_implicit_arg(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        index_wordptr: V<Word64>,
        imm: CallIndirectImmediate,
        needs_type_or_null_check: bool,
    ) -> pair<V<Word32>, V<ExposedTrustedObject>> {
        const { assert!(V8_MAX_WASM_TABLE_SIZE < MAX_INT as usize) };
        let table = imm.table_imm.table;
        // Step 1: Load the indirect function tables for this table.
        let dispatch_table: V<WasmDispatchTable> = if imm.table_imm.base.index == 0 {
            V::<WasmDispatchTable>::cast::<Object>(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_protected_pointer_field::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    V::<Object>::from_v::<WasmTrustedInstanceData>(InstanceCache::trusted_instance_data(
                        (*this).instance_cache,
                    )),
                    LoadOpKind::tagged_base(),
                    WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLE0_OFFSET as i32,
                ),
            )
        } else {
            let dispatch_tables = V::<ProtectedFixedArray>::cast::<Object>(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_protected_pointer_field::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    V::<Object>::from_v::<WasmTrustedInstanceData>(InstanceCache::trusted_instance_data(
                        (*this).instance_cache,
                    )),
                    LoadOpKind::tagged_base().immutable(),
                    WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLES_OFFSET as i32,
                ),
            );
            V::<WasmDispatchTable>::cast::<Object>(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_protected_fixed_array_element(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    dispatch_tables,
                    imm.table_imm.base.index as i32,
                ),
            )
        };
        // Step 2: Bounds check against the table size.
        let needs_dynamic_size = !(*table).has_maximum_size || (*table).maximum_size != (*table).initial_size as usize;
        let table_length: V<Word32> = if needs_dynamic_size {
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_field::<Word32, (), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                V::<Object>::from_v::<WasmDispatchTable>(dispatch_table),
                &AccessBuilder::for_wasm_dispatch_table_length(),
            )
        } else {
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant::<
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                (*table).initial_size,
            )
        };
        let in_bounds = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint_ptr_less_than(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word64, usize>::from_v(index_wordptr),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_uint_ptr(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    table_length,
                ),
            ),
        );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(in_bounds),
            trap_id::TRAP_TABLE_OUT_OF_BOUNDS,
        );
        // Step 3: Check the canonical real signature against the canonical declared
        // signature.
        let sig_index = imm.sig_imm.base.index;
        let needs_type_check = needs_type_or_null_check
            && !equivalent_types(
                (*table).type_.as_non_null(),
                ValueType::ref_(SigIndexImmediate::heap_type(&raw const imm.sig_imm)),
                (*decoder).base.module,
            );
        let needs_null_check = needs_type_or_null_check && (*table).type_.base.is_nullable();
        let dispatch_table_entry_offset = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_mul(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(index_wordptr),
                    ConstOrV::<Word64, usize>::new(WasmDispatchTable::ENTRY_SIZE),
                ),
            ),
            ConstOrV::<Word64, usize>::new(WasmDispatchTable::ENTRIES_OFFSET),
        );
        if needs_type_check {
            let sig_id = WasmModule::canonical_sig_id((*(*this).env).module, sig_index);
            let expected_canonical_sig =
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::relocatable_wasm_canonical_signature_id(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    sig_id.base.index,
                );
            let loaded_sig = V::<Word32>::from_op_index(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_optional_op_index_u8::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    dispatch_table.base,
                    OptionalOpIndex::from_op_index(dispatch_table_entry_offset.base),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::uint32(),
                    WasmDispatchTable::SIG_BIAS as i32,
                    0,
                ),
            );
            let sigs_match = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConstOrV::<Word32, u32>::from_v(expected_canonical_sig),
                ConstOrV::<Word32, u32>::from_v(loaded_sig),
            );
            if !(*WasmModule::type_((*decoder).base.module, sig_index)).is_final {
                // In this case, a full type check is needed.
                rt::object!(
                    Label<LabelBase_2<false>>,
                    end = Label::<LabelBase_2<false>>::construct_assembler::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                        SelectLoweringReducer<
                            DataViewLoweringReducer<
                                VariableReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                >,
                            >,
                        >,
                    >(
                        (*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                // First, check if signatures happen to match exactly.
                goto_if_3!(this, ConditionWithHint::new(sigs_match, BranchHint::None), end);
                if needs_null_check {
                    // Trap on null element.
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                ConstOrV::<Word32, u32>::from_v(loaded_sig),
                                ConstOrV::<Word32, u32>::new(u32::MAX),
                            ),
                        ),
                        trap_id::TRAP_NULL_FUNC,
                    );
                }
                let formal_rtt = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::rtt_canon(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    InstanceCache::managed_object_maps((*this).instance_cache),
                    sig_index,
                );
                let rtt_depth = get_subtyping_depth((*decoder).base.module, sig_index);
                // Since we have the canonical index of the real rtt, we have to load it
                // from the isolate rtt-array (which is canonically indexed). Since this
                // reference is weak, we have to promote it to a strong reference.
                // Note: The reference cannot have been cleared: Since the loaded_sig
                // corresponds to a function of the same canonical type, that function
                // will have kept the type alive.
                let rtts = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_root::<
                    WeakFixedArray,
                    { RootIndex::WasmCanonicalRtts as u16 },
                >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )));
                let weak_rtt = V::<Object>::from_op_index(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_optional_op_index_u8::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        rtts.base,
                        OptionalOpIndex::from_op_index(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_int32_to_int_ptr(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                ConstOrV::<Word32, u32>::from_v(loaded_sig),
                            )
                            .base,
                        ),
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::tagged_pointer(),
                        WeakFixedArray::offset_of_data_start_weak_fixed_array(),
                        TAGGED_SIZE_LOG2 as u8,
                    ),
                );
                let real_rtt = V::<Map>::cast::<Object>(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_word_ptr_to_tagged::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word_ptr_bitwise_and(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_heap_object_to_word_ptr_2::<(), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), V::<HeapObject>::cast::<Object>(weak_rtt))), ConstOrV::<Word64, usize>::new(!WEAK_HEAP_OBJECT_MASK)))));
                let type_info =
                    V::<WasmTypeInfo>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        real_rtt.base,
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::tagged_pointer(),
                        offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
                    ));
                // If the depth of the rtt is known to be less than the minimum
                // supertype array length, we can access the supertype without
                // bounds-checking the supertype array.
                if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
                    let supertypes_length = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::untag_smi_smi_2::<
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        V::<Smi>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            type_info.base,
                            LoadOpKind::tagged_base(),
                            MemoryRepresentation::tagged_signed(),
                            offset_of!(WasmTypeInfo, supertypes_length) as i32,
                        )),
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not_eager_frame_state(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                ConstOrV::<Word32, u32>::new(rtt_depth as u32),
                                ConstOrV::<Word32, u32>::from_v(supertypes_length),
                            ),
                        ),
                        OptionalV::<EagerFrameState>::from_index_op_index(OpIndex::invalid()),
                        trap_id::TRAP_FUNC_SIG_MISMATCH,
                    );
                }
                let maybe_match =
                    V::<Map>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        type_info.base,
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::tagged_pointer(),
                        WasmTypeInfo::SUPERTYPES_OFFSET.wrapping_add(TAGGED_SIZE.wrapping_mul(rtt_depth)),
                    ));
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            V::<MaybeObject>::from_v::<Map>(maybe_match),
                            V::<MaybeObject>::from_v::<Map>(formal_rtt),
                        ),
                    ),
                    OptionalV::<EagerFrameState>::from_index_op_index(OpIndex::invalid()),
                    trap_id::TRAP_FUNC_SIG_MISMATCH,
                );
                goto!(this, end);
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    end,
                    SourceLocation::current_if_debug(),
                )
                .parts();
            } else {
                // In this case, signatures must match exactly.
                if needs_null_check {
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    &raw mut state,
                                );
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(sigs_match, BranchHint::True), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerVariableReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerVariableReducer,
                                                >,
                                            )),
                                            ConstOrV::<Word32, u32>::new(u32::MAX),
                                            ConstOrV::<Word32, u32>::from_v(loaded_sig),
                                        ),
                                    ),
                                    trap_id::TRAP_NULL_FUNC,
                                );
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerVariableReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    )),
                                    ConstOrV::<Word32, u32>::new(1),
                                    trap_id::TRAP_FUNC_SIG_MISMATCH,
                                );
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::unreachable::<
                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                                    (),
                                    (),
                                    (),
                                >(rt::base_after::<AssemblerData, _, _>(
                                    WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerVariableReducer,
                                        >,
                                    ),
                                ));
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                } else {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(sigs_match),
                        trap_id::TRAP_FUNC_SIG_MISMATCH,
                    );
                }
            }
        } else if needs_null_check {
            let loaded_sig = V::<Word32>::from_op_index(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_optional_op_index_u8::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    dispatch_table.base,
                    OptionalOpIndex::from_op_index(dispatch_table_entry_offset.base),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::uint32(),
                    WasmDispatchTable::SIG_BIAS as i32,
                    0,
                ),
            );
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::new(u32::MAX),
                        ConstOrV::<Word32, u32>::from_v(loaded_sig),
                    ),
                ),
                trap_id::TRAP_NULL_FUNC,
            );
        }
        // Step 4: Extract ref and target.
        let target = V::<Word32>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_optional_op_index_u8::<
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                dispatch_table.base,
                OptionalOpIndex::from_op_index(dispatch_table_entry_offset.base),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::uint32(),
                WasmDispatchTable::TARGET_BIAS as i32,
                0,
            ),
        );
        let implicit_arg = V::<ExposedTrustedObject>::cast::<Object>(
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_protected_pointer_field_word64::<
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                V::<Object>::from_v::<WasmDispatchTable>(dispatch_table),
                OptionalV::<Word64>::from_v(dispatch_table_entry_offset),
                LoadOpKind::tagged_base(),
                WasmDispatchTable::IMPLICIT_ARG_BIAS as i32,
                0,
            ),
        );
        pair::with_u1(target, implicit_arg)
    }

    /// Load the call target and implicit arg (WasmTrustedInstanceData or
    /// WasmImportData) from a function reference.
    #[inline]
    pub unsafe fn build_function_reference_target_and_implicit_arg(
        this: *mut Self,
        mut func_ref: V<WasmFuncRef>,
        type_: ValueType,
    ) -> pair<V<Word32>, V<ExposedTrustedObject>> {
        if type_.base.is_nullable() && matches!((*this).null_check_strategy, NullCheckStrategy::Explicit) {
            func_ref = V::<WasmFuncRef>::cast::<Object>(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::assert_not_null(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    V::<Object>::from_v::<WasmFuncRef>(func_ref),
                    type_,
                    trap_id::TRAP_NULL_DEREFERENCE,
                ),
            );
        }
        let load_kind: LoadOpKind =
            if type_.base.is_nullable() && matches!((*this).null_check_strategy, NullCheckStrategy::TrapHandler) {
                LoadOpKind::trap_on_null().immutable()
            } else {
                LoadOpKind::tagged_base().immutable()
            };
        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::build_function_target_and_implicit_arg::<List1ReducerBase, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), (), (), ()>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>, WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::load_internal_function_from_func_ref::<List1ReducerBase, (), AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), (), (), (), ()>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>, func_ref, load_kind))
    }

    #[inline]
    pub unsafe fn build_wasm_maybe_return_call(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        sig: *const FunctionSig,
        callee: V<CallTarget>,
        ref_: V<HeapObject>,
        args: *const Value,
        call_kind: WasmCallKind,
    ) {
        if matches!(
            (*this).mode,
            TurboshaftGraphBuildingInterfaceMode::Regular | TurboshaftGraphBuildingInterfaceMode::InlinedTailCall
        ) {
            let descriptor = TSCallDescriptor::create(
                get_wasm_call_descriptor::<ValueType>(
                    AssemblerDataViewLoweringReducerVariableReducer::graph_zone(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    sig,
                    call_kind,
                    false,
                ),
                CanThrow::new(true),
                LazyDeoptOnThrow::new(false),
                AssemblerDataViewLoweringReducerVariableReducer::graph_zone(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                std::ptr::null::<JSWasmCallParameters>(),
            );
            rt::local!(SmallZoneVector<OpIndex, 16>, arg_indices = SmallZoneVector::<OpIndex, 16>::construct_with_size::<{ INLINE_SIZE_16 }>(FunctionSig::parameter_count(sig).wrapping_add(1), (*decoder).base.zone));
            *SmallVectorZoneAllocator::<OpIndex, 16>::index_mut(
                arg_indices as *mut SmallVectorZoneAllocator<OpIndex, 16>,
                0,
            ) = ref_.base;
            let mut i: u32 = 0;
            while (i as usize) < FunctionSig::parameter_count(sig) {
                *SmallVectorZoneAllocator::<OpIndex, 16>::index_mut(
                    arg_indices as *mut SmallVectorZoneAllocator<OpIndex, 16>,
                    i.wrapping_add(1) as usize,
                ) = (*args.offset(i as isize)).op.base;
                i = i.wrapping_add(1);
            }
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::tail_call::<
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                callee,
                vector_of_small_zone_vector::<OpIndex, 16>(arg_indices).to_op_index_vector(),
                descriptor,
            );
        } else {
            if AssemblerDataViewLoweringReducerVariableReducer::generating_unreachable_operations(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                ),
            ) {
                return;
            }
            // This is a tail call in the inlinee, which in turn was a regular call.
            // Transform the tail call into a regular call, and return the return
            // values to the caller.
            let return_count = FunctionSig::return_count(sig);
            rt::local!(SmallZoneVector<Value, 16>, returns = SmallZoneVector::<Value, 16>::construct::<{ INLINE_SIZE_16 }>((*decoder).base.zone));
            SmallVectorZoneAllocator::<Value, 16>::resize_no_init(
                returns as *mut SmallVectorZoneAllocator<Value, 16>,
                return_count,
            );
            // Since an exception in a tail call cannot be caught in this frame, we
            // should only catch exceptions in the generated call if this is a
            // recursively inlined function, and the parent frame provides a handler.
            Self::build_wasm_call(
                this,
                decoder,
                sig,
                callee,
                ref_,
                args,
                SmallVectorZoneAllocator::<Value, 16>::data(returns as *mut SmallVectorZoneAllocator<Value, 16>),
                call_kind,
                CheckForException::CatchInParentFrame,
            );
            for i in 0..return_count {
                BlockPhis::add_input_for_phi(
                    (*this).return_phis,
                    i,
                    (*SmallVectorZoneAllocator::<Value, 16>::index_mut(
                        returns as *mut SmallVectorZoneAllocator<Value, 16>,
                        i,
                    ))
                    .op
                    .base,
                );
            }
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                (*this).return_block,
            );
        }
    }
}

impl TurboshaftGraphBuildingInterface {
    #[inline]
    pub unsafe fn change_smi_to_uint32(this: *mut Self, value: V<Smi>) -> V<Word32> {
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_shift_right_logical_2(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast::<Smi>(value)),
            ConstOrV::<Word32, u32>::new((SMI_SHIFT_SIZE + SMI_TAG_SIZE) as u32),
        )
    }

    #[inline]
    pub unsafe fn build_encode_exception32_bit_value(
        this: *mut Self,
        values_array: V<FixedArray>,
        index: u32,
        value: V<Word32>,
    ) {
        let upper_half = Self::change_uint31_to_smi(
            this,
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_shift_right_logical_2(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConstOrV::<Word32, u32>::from_v(value),
                ConstOrV::<Word32, u32>::new(16),
            ),
        );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::store_fixed_array_element_i32::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            values_array,
            index as i32,
            V::<Object>::from_v::<Smi>(upper_half),
            WriteBarrierKind::NoWriteBarrier,
            /* maybe_initializing_or_transitioning= */ true,
        );
        let lower_half = Self::change_uint31_to_smi(
            this,
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConstOrV::<Word32, u32>::from_v(value),
                ConstOrV::<Word32, u32>::new(0xffff),
            ),
        );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::store_fixed_array_element_i32::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            values_array,
            index.wrapping_add(1) as i32,
            V::<Object>::from_v::<Smi>(lower_half),
            WriteBarrierKind::NoWriteBarrier,
            /* maybe_initializing_or_transitioning= */ true,
        );
    }

    #[inline]
    pub unsafe fn build_decode_exception64_bit_value(
        this: *mut Self,
        exception_values_array: V<FixedArray>,
        index: i32,
    ) -> V<Word64> {
        let upper_half = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_shift_left::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_uint64(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(Self::build_decode_exception32_bit_value(
                        this,
                        exception_values_array,
                        index,
                    )),
                ),
            ),
            ConstOrV::<Word32, u32>::new(32),
        );
        let lower_half = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::change_uint32_to_uint64(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(Self::build_decode_exception32_bit_value(
                this,
                exception_values_array,
                index.wrapping_add(2),
            )),
        );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word64_bitwise_or(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word64, usize>::from_v(upper_half),
            ConstOrV::<Word64, usize>::from_v(lower_half),
        )
    }

    #[inline]
    pub unsafe fn unpack_wasm_exception(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        exception: V<Object>,
        values: Vector<Value>,
    ) {
        let values_symbol = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::root_constant::<
            Symbol,
            { RootIndex::KwasmExceptionValuesSymbol as u16 },
        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerVariableReducer,
        >::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
        )));
        let exception_values_array =
            V::<FixedArray>::cast::<Object>(Self::call_builtin_through_jumptable_wasm_get_own_property(
                this,
                decoder,
                initializer_list::of(&[exception.base, values_symbol.base]),
                CheckForException::No,
            ));
        let mut index: i32 = 0;
        for value in rt::each(values.begin(), values.end()) {
            match (*value).base.type_.base.kind() {
                ValueKind::I32 => {
                    (*value).op = V::<Any>::from_v::<Word32>(Self::build_decode_exception32_bit_value(
                        this,
                        exception_values_array,
                        index,
                    ));
                    index = index.wrapping_add(2);
                }
                ValueKind::I64 => {
                    (*value).op = V::<Any>::from_v::<Word64>(Self::build_decode_exception64_bit_value(
                        this,
                        exception_values_array,
                        index,
                    ));
                    index = index.wrapping_add(4);
                }
                ValueKind::F32 => {
                    (*value).op = V::<Any>::from_v::<Float32>(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_word32_to_float32(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(Self::build_decode_exception32_bit_value(
                                this,
                                exception_values_array,
                                index,
                            )),
                        ),
                    );
                    index = index.wrapping_add(2);
                }
                ValueKind::F64 => {
                    (*value).op = V::<Any>::from_v::<Float64>(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::bitcast_word64_to_float64::<
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word64, usize>::from_v(Self::build_decode_exception64_bit_value(
                                this,
                                exception_values_array,
                                index,
                            )),
                        ),
                    );
                    index = index.wrapping_add(4);
                }
                ValueKind::S128 => {
                    let mut value_s128 = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::simd128_splat_2::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        V::<Any>::from_v::<Word32>(Self::build_decode_exception32_bit_value(
                            this,
                            exception_values_array,
                            index,
                        )),
                        Simd128SplatOpKind::I32x4,
                    );
                    index = index.wrapping_add(2);
                    value_s128 = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::simd128_replace_lane::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        value_s128,
                        V::<Any>::from_v::<Word32>(Self::build_decode_exception32_bit_value(
                            this,
                            exception_values_array,
                            index,
                        )),
                        Simd128ReplaceLaneOpKind::I32x4,
                        1,
                    );
                    index = index.wrapping_add(2);
                    value_s128 = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::simd128_replace_lane::<
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        value_s128,
                        V::<Any>::from_v::<Word32>(Self::build_decode_exception32_bit_value(
                            this,
                            exception_values_array,
                            index,
                        )),
                        Simd128ReplaceLaneOpKind::I32x4,
                        2,
                    );
                    index = index.wrapping_add(2);
                    (*value).op = V::<Any>::from_v::<Simd128>(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::simd128_replace_lane::<
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            value_s128,
                            V::<Any>::from_v::<Word32>(Self::build_decode_exception32_bit_value(
                                this,
                                exception_values_array,
                                index,
                            )),
                            Simd128ReplaceLaneOpKind::I32x4,
                            3,
                        ),
                    );
                    index = index.wrapping_add(2);
                }
                ValueKind::Ref | ValueKind::RefNull => {
                    (*value).op = V::<Any>::from_v::<Object>(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::annotate_wasm_type::<
                            Object,
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_fixed_array_element(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerVariableReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                exception_values_array,
                                index,
                            ),
                            (*value).base.type_,
                        ),
                    );
                    index = index.wrapping_add(1);
                }
                ValueKind::I8
                | ValueKind::I16
                | ValueKind::F16
                | ValueKind::Void
                | ValueKind::Top
                | ValueKind::Bottom => {
                    unreachable!();
                }
            }
        }
    }

    #[inline]
    pub unsafe fn bounds_check_array_with_length(
        this: *mut Self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        length: V<Word32>,
        null_check: CheckForNull,
        shared_base: SharedFlag,
    ) -> V<WasmArray> {
        if V8_FLAGS.wasm_skip_bounds_checks.to_bool() {
            return V::cast::<Union<WasmArray, WasmNull>>(array);
        }
        let array_length = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::array_length(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            array,
            null_check,
            shared_base,
        );
        let range_end = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(index),
            ConstOrV::<Word32, u32>::from_v(length),
        );
        // OOB if (index + length > array.len).
        // OOB if (index + length) overflows.
        let range_valid = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(range_end),
                    ConstOrV::<Word32, u32>::from_v(array_length),
                ),
            ),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(index),
                    ConstOrV::<Word32, u32>::from_v(range_end),
                ),
            ),
        );
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::trap_if_not(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(range_valid),
            trap_id::TRAP_ARRAY_OUT_OF_BOUNDS,
        );
        // The array is now guaranteed to be non-null.
        V::cast::<Union<WasmArray, WasmNull>>(array)
    }

    #[inline]
    pub unsafe fn array_fill_impl(
        this: *mut Self,
        array: V<WasmArray>,
        mut index: V<Word32>,
        value: V<Any>,
        mut length: OpIndex,
        type_: *const ArrayType,
        write_barrier: WriteBarrierKind,
        kind: ArraySetOpKind,
    ) {
        let element_type = (*type_).element_type();
        // Initialize the array. Use an external function for large arrays with
        // null/number initializer. Use a loop for small arrays and reference arrays
        // with a non-null initial value.
        rt::object!(
            Label<LabelBase_2<false>>,
            done = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerDataViewLoweringReducerVariableReducer,
                SelectLoweringReducer<
                    DataViewLoweringReducer<
                        VariableReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >,
                    >,
                >,
            >((*this).base.asm, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // The builtin cannot handle s128 values other than 0.
        if !(WASM_S128.eq(element_type) && !Self::is_simd128_zero_constant(this, value.base)) {
            let array_new_minimum_size_for_mem_set: u32 = 16;
            {
                let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            &raw mut state,
                        );
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_op_index(length), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), array_new_minimum_size_for_mem_set))), BranchHint::None), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        let stack_slot = Self::store_in_stack_slot(this, value.base, element_type).base;
                        let mut arg_types: [MachineType; 6] = [
                            MachineType::TaggedPointer(),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Pointer(),
                        ];
                        let sig = MachineSignature::new(0, 6, &raw mut arg_types as *const MachineType);
                        let write_barrier_bool: i32 =
                            if matches!(write_barrier, WriteBarrierKind::FullWriteBarrier) { 1 } else { 0 };
                        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::call_c_initializer_list::<List1ReducerBase>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>, &raw const sig, ExternalReference::wasm_array_fill(), initializer_list::of(&[array.base, index.base, length, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), write_barrier_bool).base, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), element_type.base.raw_bit_field()).base, stack_slot]));
                        goto!(this, done);
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
        rt::object!(ScopedVar<Word32, AssemblerDataViewLoweringReducerVariableReducer>, current_index = ScopedVar::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::construct_const_or_v::<Self, u32, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(this, ConstOrV::<Word32, u32>::from_v(index)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_2<V<Word32>>);
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_while(
                    parts,
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    {
                        function_2::<V<Word32>>::construct::<ArrayFillImplClosure>(
                            t.p(),
                            ArrayFillImplClosure {
                                this_: this,
                                current_index,
                                index: &raw mut index,
                                length: &raw mut length,
                            },
                        );
                        t.live()
                    },
                );
            }
            let _parts = rt::guard(parts);
            let run_loop_9279 = &raw mut (*parts).__base.base___tuple_leaf.__value;
            let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
            let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
            while *run_loop_9279 {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::array_set::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    V::<Union<WasmArray, WasmNull>>::from_v::<WasmArray>(array),
                    Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::to_word32_v::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    >(
                        current_index as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>
                    ),
                    value,
                    (*type_).element_type(),
                    (*type_).base.is_shared(),
                    optional::<u8>::new_2(),
                    write_barrier,
                    kind,
                );
                Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::assign::<
                    ConstOrV<Word32, u32>,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    List1ReducerBase,
                >(
                    current_index as *mut Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>,
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::to_word32_const_or_v::<
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >(
                                current_index as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>
                            ),
                            ConstOrV::<Word32, u32>::new(1),
                        ),
                    ),
                );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_while_loop(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    loop_header_xx,
                    loop_exit_xx,
                );
                *run_loop_9279 = false;
            }
        }
        goto!(this, done);
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts();
    }
}

impl ArrayFillImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<Word32> {
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::resolve_word32_3(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                (*this).this_ as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            &ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        (*this).this_ as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    Var::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::to_word32_const_or_v::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    >(
                        (*this).current_index as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>
                    ),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerVariableReducer,
                            >::asm(
                                (*this).this_
                                    as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(*(*this).index),
                            ConstOrV::<Word32, u32>::from_op_index(*(*this).length),
                        ),
                    ),
                ),
            ),
        )
    }
}

impl TurboshaftGraphBuildingInterface {
    #[inline]
    pub unsafe fn inline_wasm_call(
        this: *mut Self,
        decoder: *mut WasmFullDecoderTurboshaftGraphBuildingInterface,
        mut func_index: u32,
        sig: *const FunctionSig,
        feedback_case: u32,
        mut is_tail_call: bool,
        args: *const Value,
        returns: *mut Value,
    ) {
        let inlinee = vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*(*decoder).base.module).functions,
            func_index as usize,
        );
        // In a corrupted sandbox, we can't trust the collected feedback.
        sbxcheck!(
            Self::inline_target_is_type_compatible(this, (*decoder).base.module, sig, (*inlinee).sig),
            c"InlineTargetIsTypeCompatible(decoder->module_, sig, inlinee.sig)"
        );
        if !V8_FLAGS.liftoff.to_bool()
            && ZoneVector::<WasmInliningPosition>::size((*this).inlining_positions)
                == InliningTree::MAX_INLINED_COUNT as usize
        {
            // We've exceeded `MAX_INLINED_COUNT` inlinees. This can happen when
            // `--no-liftoff` because in this case we can inline functions that were
            // not part of the inlining tree. Just emit a regular call.
            let callee = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::relocatable_constant::<
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                func_index as isize,
                RelocInfoMode::WASM_CALL,
            );
            let instance_data = InstanceCache::trusted_instance_data((*this).instance_cache);
            if is_tail_call {
                Self::build_wasm_maybe_return_call(
                    this,
                    decoder,
                    sig,
                    V::<CallTarget>::from_v::<Word64>(callee),
                    V::<HeapObject>::from_v::<WasmTrustedInstanceData>(instance_data),
                    args,
                    WasmCallKind::WasmFunction,
                );
            } else {
                Self::build_wasm_call(
                    this,
                    decoder,
                    sig,
                    V::<CallTarget>::from_v::<Word64>(callee),
                    V::<HeapObject>::from_v::<WasmTrustedInstanceData>(instance_data),
                    args,
                    returns,
                    WasmCallKind::WasmFunction,
                    CheckForException::CatchInThisFrame,
                );
            }
            return;
        }
        // When the root function inlines a tail call, inline_wasm_call sets
        // frame_state = parent_frame_state without calling create_frame_state on the
        // root function. Therefore we have to ensure here that the top-level
        // function is compilable with Liftoff. Otherwise, the following sequence
        // may happen: When the inlinee's deopt triggers at runtime,
        // `Deoptimizer::do_compute_output_frames_wasm_impl` sees
        // `translated_state.frames()[0].wasm_function_index() !=
        //  compiled_optimized_wasm_code->index()` and calls
        // `compile_with_liftoff_and_get_deopt_info` on the root function to invalidate
        // its optimized code, which fails Liftoff compilation and crashes in
        // `native_module->add_compiled_code(result)`.
        if Self::deopts_enabled(this)
            && matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::Regular)
            && is_tail_call
        {
            if Self::get_liftoff_frame_size(this, decoder) == FunctionTypeFeedback::UNINITIALIZED_LIFTOFF_FRAME_SIZE {
                Self::disable_deopts(this);
            }
        }
        rt::local!(SmallZoneVector<OpIndex, 16>, inlinee_args = SmallZoneVector::<OpIndex, 16>::construct_with_size::<{ INLINE_SIZE_16 }>(FunctionSig::parameter_count((*inlinee).sig).wrapping_add(1), (*decoder).base.zone));
        *SmallVectorZoneAllocator::<OpIndex, 16>::index_mut(
            inlinee_args as *mut SmallVectorZoneAllocator<OpIndex, 16>,
            0,
        ) = InstanceCache::trusted_instance_data((*this).instance_cache).base;
        let mut i: usize = 0;
        while i < FunctionSig::parameter_count((*inlinee).sig) {
            *SmallVectorZoneAllocator::<OpIndex, 16>::index_mut(
                inlinee_args as *mut SmallVectorZoneAllocator<OpIndex, 16>,
                i + 1,
            ) = (*args.add(i)).op.base;
            i += 1;
        }
        let function_bytes = WireBytesStorage::get_code((*this).wire_bytes, (*inlinee).code);
        let inlinee_body =
            FunctionBody::new((*inlinee).sig, (*inlinee).code.offset(), function_bytes.begin(), function_bytes.end());
        // If this is eager streaming compilation, the inlinee might not have been
        // validated yet, so do that now.
        if {
            rt::temp!(t, VoidResult);
            strong_alias::eq::<ValidationFlagTag>((*this).validate_inlinees, MUST_VALIDATE)
                && VoidResult::failed({
                    validate_function_body(
                        t.p(),
                        (*decoder).base.zone,
                        (*decoder).base.enabled,
                        (*decoder).base.module,
                        (*decoder).base.detected,
                        &raw const inlinee_body,
                    );
                    t.live()
                })
        } {
            // At this point we cannot easily raise a compilation error any more.
            // Since this situation is highly unlikely though, we just ignore this
            // inlinee, emit a regular call, and move on. The same validation error
            // will be triggered again when actually compiling the invalid function.
            let callee = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::relocatable_constant::<
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                func_index as isize,
                RelocInfoMode::WASM_CALL,
            );
            let instance_data = InstanceCache::trusted_instance_data((*this).instance_cache);
            if is_tail_call {
                Self::build_wasm_maybe_return_call(
                    this,
                    decoder,
                    sig,
                    V::<CallTarget>::from_v::<Word64>(callee),
                    V::<HeapObject>::from_v::<WasmTrustedInstanceData>(instance_data),
                    args,
                    WasmCallKind::WasmFunction,
                );
            } else {
                Self::build_wasm_call(
                    this,
                    decoder,
                    sig,
                    V::<CallTarget>::from_v::<Word64>(callee),
                    V::<HeapObject>::from_v::<WasmTrustedInstanceData>(instance_data),
                    args,
                    returns,
                    WasmCallKind::WasmFunction,
                    CheckForException::CatchInThisFrame,
                );
            }
            return;
        }
        let mut fresh_return_phis = BlockPhis::new((*decoder).base.zone);
        let mut inlinee_mode = TurboshaftGraphBuildingInterfaceMode::Regular;
        let mut callee_catch_block: *mut Block = std::ptr::null_mut::<Block>();
        let mut callee_return_block: *mut Block;
        let mut inlinee_return_phis: *mut BlockPhis;
        if is_tail_call {
            if matches!(
                (*this).mode,
                TurboshaftGraphBuildingInterfaceMode::InlinedTailCall | TurboshaftGraphBuildingInterfaceMode::Regular
            ) {
                inlinee_mode = TurboshaftGraphBuildingInterfaceMode::InlinedTailCall;
                callee_return_block = std::ptr::null_mut::<Block>();
                inlinee_return_phis = std::ptr::null_mut::<BlockPhis>();
            } else {
                // A tail call inlined inside a regular call inherits its settings,
                // as any `return` statement returns to the nearest non-tail caller.
                inlinee_mode = (*this).mode;
                callee_return_block = (*this).return_block;
                inlinee_return_phis = (*this).return_phis;
                if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::InlinedWithCatch) {
                    callee_catch_block = (*this).return_catch_block;
                }
            }
        } else {
            // Regular call (i.e. not a tail call).
            if matches!((*this).mode, TurboshaftGraphBuildingInterfaceMode::InlinedWithCatch)
                || WasmFullDecoderTurboshaftGraphBuildingInterface::current_catch(decoder) != -1
            {
                inlinee_mode = TurboshaftGraphBuildingInterfaceMode::InlinedWithCatch;
                // TODO(14108): If this is a nested inlining, can we forward the
                // caller's catch block instead?
                callee_catch_block =
                    AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    ));
            } else {
                inlinee_mode = TurboshaftGraphBuildingInterfaceMode::InlinedUnhandled;
            }
            callee_return_block = AssemblerDataViewLoweringReducerVariableReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            ));
            inlinee_return_phis = &raw mut fresh_return_phis;
        }
        let mut frame_state = OptionalV::<EagerFrameState>::new();
        if Self::deopts_enabled(this) {
            frame_state = if is_tail_call {
                (*this).parent_frame_state
            } else {
                OptionalV::<EagerFrameState>::from_v(Self::create_frame_state(
                    this,
                    decoder,
                    sig,
                    /* funcref */ std::ptr::null::<Value>(),
                    /* args */ std::ptr::null::<Value>(),
                ))
            };
        }
        rt::object!(
            inlinee_decoder = WasmFullDecoderTurboshaftGraphBuildingInterface::construct_zone(
                (*decoder).base.zone,
                (*decoder).base.module,
                (*decoder).base.enabled,
                (*decoder).base.detected,
                &raw const inlinee_body,
                &raw const (*decoder).base.zone,
                &raw mut (*this).env,
                (*this).base.asm,
                &raw mut inlinee_mode,
                (*this).instance_cache,
                &raw mut (*this).assumptions,
                &raw mut (*this).inlining_positions,
                &raw mut func_index,
                &raw mut (*this).wire_bytes,
                &raw mut (*this).validate_inlinees,
                &mut vector_of_small_zone_vector::<OpIndex, 16>(inlinee_args),
                &raw mut callee_return_block,
                &raw mut inlinee_return_phis,
                &raw mut callee_catch_block,
                &raw mut is_tail_call,
                &raw mut frame_state,
                &raw mut (*this).counter_updates
            )
        );
        let call_position = SourcePosition::new(
            WasmFullDecoderTurboshaftGraphBuildingInterface::position(decoder),
            if (*this).inlining_id == Self::NO_INLINING_ID {
                SourcePosition::NOT_INLINED
            } else {
                (*this).inlining_id as i32
            },
        );
        ZoneVector::<WasmInliningPosition>::push_back(
            (*this).inlining_positions,
            &mut WasmInliningPosition {
                inlinee_func_index: func_index as i32,
                was_tail_call: is_tail_call,
                caller_pos: call_position,
            },
        );
        Self::set_inlining_id(
            WasmFullDecoderTurboshaftGraphBuildingInterface::interface(inlinee_decoder),
            ZoneVector::<WasmInliningPosition>::size((*this).inlining_positions).wrapping_sub(1) as u8,
        );
        Self::set_parent_position(
            WasmFullDecoderTurboshaftGraphBuildingInterface::interface(inlinee_decoder),
            call_position,
        );
        // Explicitly disable deopts if it has already been disabled for this
        // function.
        if !Self::deopts_enabled(this) {
            Self::disable_deopts(WasmFullDecoderTurboshaftGraphBuildingInterface::interface(inlinee_decoder));
        }
        if !(*this).inlining_decisions.is_null() && InliningTree::feedback_found((*this).inlining_decisions) {
            if matches!(InliningTree::mode((*this).inlining_decisions), InliningTreeMode::Vector) {
                Self::set_inlining_decisions(
                    WasmFullDecoderTurboshaftGraphBuildingInterface::interface(inlinee_decoder),
                    *(*InliningTree::function_calls((*this).inlining_decisions).index((*this).feedback_slot as usize))
                        .index(feedback_case as usize),
                );
            } else {
                Self::set_inlining_decisions(
                    WasmFullDecoderTurboshaftGraphBuildingInterface::interface(inlinee_decoder),
                    *(*MapInliningTree::index(
                        InliningTree::function_calls_map((*this).inlining_decisions) as *mut MapInliningTree,
                        &mut WasmFullDecoderTurboshaftGraphBuildingInterface::pc_relative_offset(decoder),
                    ))
                    .index(feedback_case as usize),
                );
            }
        }
        if !V8_FLAGS.liftoff.to_bool() {
            (*this).no_liftoff_inlining_budget =
                (*this).no_liftoff_inlining_budget.wrapping_sub((*inlinee).code.length() as i32);
            Self::set_no_liftoff_inlining_budget(
                WasmFullDecoderTurboshaftGraphBuildingInterface::interface(inlinee_decoder),
                (*this).no_liftoff_inlining_budget,
            );
        }
        WasmFullDecoderTurboshaftGraphBuildingInterface::decode(inlinee_decoder);
        // The function was already validated, so decoding cannot fail.
        if !is_tail_call
            && matches!(inlinee_mode, TurboshaftGraphBuildingInterfaceMode::InlinedWithCatch)
            && !BlockPhis::incoming_exceptions(inlinee_return_phis).empty()
        {
            // We need to handle exceptions in the inlined call.
            AssemblerDataViewLoweringReducerVariableReducer::bind(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                ),
                callee_catch_block,
            );
            let exception = Self::maybe_phi(
                this,
                BlockPhis::incoming_exceptions(inlinee_return_phis),
                WASM_EXTERN_REF.base.to_value_type(),
            );
            let handled_in_this_frame = WasmFullDecoderTurboshaftGraphBuildingInterface::current_catch(decoder) != -1;
            let catch_block: *mut Block;
            if handled_in_this_frame {
                let current_catch = WasmFullDecoderTurboshaftGraphBuildingInterface::control_at(
                    decoder,
                    WasmFullDecoderTurboshaftGraphBuildingInterface::control_depth_of_current_catch(decoder),
                );
                catch_block = (*current_catch).false_or_loop_or_catch_block;
                Self::setup_control_flow_edge(
                    this,
                    decoder,
                    catch_block,
                    0,
                    V::<Object>::from_op_index(exception),
                    std::ptr::null_mut::<Merge<Value>>(),
                );
            } else {
                catch_block = (*this).return_catch_block;
                if exception.valid() {
                    BlockPhis::add_incoming_exception((*this).return_phis, exception);
                }
            }
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerVariableReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                catch_block,
            );
        }
        if !is_tail_call {
            AssemblerDataViewLoweringReducerVariableReducer::bind(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerVariableReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                ),
                callee_return_block,
            );
            let return_phis =
                Self::return_phis(WasmFullDecoderTurboshaftGraphBuildingInterface::interface(inlinee_decoder));
            let return_count = FunctionSig::return_count((*inlinee).sig);
            for i in 0..return_count {
                (*returns.add(i)).op = V::<Any>::from_op_index(Self::maybe_phi(
                    this,
                    BlockPhis::phi_inputs(return_phis, i),
                    BlockPhis::phi_type(return_phis, i),
                ));
            }
        }
        if !V8_FLAGS.liftoff.to_bool() {
            Self::set_no_liftoff_inlining_budget(
                this,
                Self::no_liftoff_inlining_budget(WasmFullDecoderTurboshaftGraphBuildingInterface::interface(
                    inlinee_decoder,
                )),
            );
        }
    }
}

rt::forward!(TurboshaftGraphBuildingInterfaceArrayCopyClosure as test_api::Call<V<Word32>, 0, (), ()>: call(this: *const Self) -> V<Word32> = Self::call);

rt::forward!(TurboshaftGraphBuildingInterfaceArrayCopyClosure_2 as test_api::Call<V<Word32>, 0, (), ()>: call(this: *const Self) -> V<Word32> = Self::call);

rt::forward!(ArrayFillImplClosure as test_api::Call<V<Word32>, 0, (), ()>: call(this: *const Self) -> V<Word32> = Self::call);
