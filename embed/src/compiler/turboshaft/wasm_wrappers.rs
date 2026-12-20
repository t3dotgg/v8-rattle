// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-wrappers-inl.h, src/compiler/turboshaft/wasm-wrappers.cc, src/compiler/turboshaft/wasm-wrappers.h
// What libv8.so has in another form than src/compiler/turboshaft/wasm_wrappers.rs, or alone.

use super::*;
use crate::src::base::logging::unreachable;
use crate::src::compiler::turboshaft::assembler::ShiftRightLogical;

impl<Assembler: Copy> WasmWrapperTSGraphBuilder<Assembler> {
    #[inline]
    pub unsafe fn heap_number_to_float64<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        input: index::V<HeapNumber>,
    ) -> index::V<Float64>
    where
        Assembler: GeneratingUnreachableOperations,
        EmitProjectionReducer<T>: ReduceOperationWith2ArgsWord32<
                index::V<Word32>,
                ExternalPointerTag,
                ReduceLoadExternalPointerContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            >,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: ShiftRightLogical + Load,
    {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_field::<
            Float64,
            T,
            EmitProjectionReducer<T>,
            U,
            V,
            W,
            X,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            index::V::<Object>::from_v::<HeapNumber>(input),
            &AccessBuilder::for_heap_number_value(),
        )
    }

    /// Jumps to `done` with the Smi value equal to `input` if `input` is in i31
    /// range, otherwise falls through.
    #[inline]
    pub unsafe fn canonicalize_heap_number<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        input: index::V<HeapNumber>,
        done: *mut Label<LabelBase<false, Object>>,
    ) where
        Assembler: NewBlock + GeneratingUnreachableOperations + CurrentBlock + Bind,
        T: Asm_4<Assembler>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: LoadHeapNumberValue
            + ReduceIfReachableChange<Float64, FloatRepresentation, WordRepresentation, index::V<Float64>>
            + Resolve<Float64, f64>
            + ReduceIfReachableComparison<index::V<Float64>, FloatRepresentation>
            + ReduceIfReachableChange<Word32, WordRepresentation, FloatRepresentation, index::V<Word32>>
            + Resolve<Word32, u32>
            + BranchAndBind
            + Goto
            + Branch
            + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + ReduceIfReachableShift<Word32, index::V<Word32>>
            + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>,
        EmitProjectionReducer<U>:
            ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<U>, V, W, X, Y, (), ()>,
    {
        rt::object!(
            Label<LabelBase_2<false>>,
            not_i31 = Label::<LabelBase_2<false>>::construct_assembler::<Assembler, T>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // The heap number might be shared, but we already checked its map, so no
        // need to mark the Load as shared here.
        let float_value = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as LoadHeapNumberValue>::load_heap_number_value(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), input);
        // Check if value is integral.
        let int_value = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::truncate_float64_to_int32_overflow_undefined_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Float64, f64>::from_v(float_value));
        let is_integral =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::float64_equal(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                ConstOrV::<Float64, f64>::from_v(float_value),
                ConstOrV::<Float64, f64>::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                >::change_int32_to_float64(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(int_value),
                )),
            );
        goto_if_not!(this, ConditionWithHint::new(is_integral, BranchHint::None), not_i31);
        // Check if value is -0.
        {
            let mut state =
                rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(int_value), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let is_minus_zero = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::int32_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Float64, f64>::from_v(float_value))), ConstOrV::<Word32, u32>::new(0));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(is_minus_zero, BranchHint::None), not_i31, rt::zeroed!(tuple_0));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), done, &TupleV::<index::V<Object>>::from_u_2::<index::V<Smi>, Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tag_smi::<U, EmitProjectionReducer<U>, V, W, X, Y>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(int_value))));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        // Check i31 range.
        goto_if_not!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::int32_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::new(INT31_MIN_VALUE as u32), ConstOrV::<Word32, u32>::from_v(int_value)), BranchHint::None), not_i31);
        goto_if_not!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::int32_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(int_value), ConstOrV::<Word32, u32>::new(INT31_MAX_VALUE as u32)), BranchHint::None), not_i31);
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            done,
            &TupleV::<index::V<Object>>::from_u_2::<index::V<Smi>, Smi>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            >::tag_smi::<
                U,
                EmitProjectionReducer<U>,
                V,
                W,
                X,
                Y,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                ConstOrV::<Word32, u32>::from_v(int_value),
            )),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            not_i31,
            SourceLocation::current_if_debug(),
        )
        .parts();
    }

    /// If the object is shared, jumps to `done` with `input`, otherwise falls back
    /// to `fallback`.
    #[inline]
    pub unsafe fn ensure_object_sharedness<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        input: index::V<HeapObject>,
        done: *mut Label<LabelBase<false, Object>>,
        fallback: *mut Label<LabelBase_2<false>>,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: ReduceIfReachableChange<Word64, WordRepresentation, WordRepresentation, index::V<Word64>>
            + Resolve<Word64, usize>
            + BranchAndBind
            + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + Resolve<Word32, u32>
            + ReduceIfReachableWordBinop<Word64, index::V<Word64>>
            + Load
            + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>
            + Goto,
        Assembler: GeneratingUnreachableOperations + CurrentBlock + NewBlock,
        EmitProjectionReducer<T>: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<T>, U, V, W, X, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<T>, X, U>,
    {
        // Bail out for read-only objects.
        let lower32 = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::truncate_word_ptr_to_word32(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::bitcast_tagged_to_word_ptr::<T, EmitProjectionReducer<T>, U, V, W, X>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<Object>::from_v::<HeapObject>(input))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(lower32),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                    >::word32_constant::<T, EmitProjectionReducer<T>, X, U>(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>,
                        )),
                        CONTIGUOUS_READ_ONLY_RESERVATION_SIZE as u32,
                    )),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<index::V<Object>>::from_u_2::<index::V<HeapObject>, HeapObject>(input),
        );
        // Bail out for already-shared objects.
        let flags = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_page_flags::<
            T,
            EmitProjectionReducer<T>,
            U,
            V,
            W,
            X,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            input,
        );
        let page_flags =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word_ptr_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                ConstOrV::<Word64, usize>::from_v(flags),
                ConstOrV::<Word64, usize>::new(MemoryChunk::IN_SHARED_HEAP.to_usize()),
            );
        // If it isn't shared yet, use the runtime function.
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word_ptr_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(page_flags),
                    ConstOrV::<Word64, usize>::new(0),
                ),
                BranchHint::False,
            ),
            fallback,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            done,
            &TupleV::<index::V<Object>>::from_u_2::<index::V<HeapObject>, HeapObject>(input),
        );
    }

    /// Checks that the object is shared or not according to `type`. If not, jumps
    /// to `type_error`. Assumes the object cannot be allocated in read-only space.
    #[inline]
    pub unsafe fn check_wasm_object_sharedness<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        input: index::V<HeapObject>,
        type_: CanonicalValueType,
        type_error: *mut Label<LabelBase_2<false>>,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: ReduceIfReachableWordBinop<Word64, index::V<Word64>>
            + Resolve<Word64, usize>
            + Load
            + BranchAndBind
            + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>,
        Assembler: GeneratingUnreachableOperations + CurrentBlock + NewBlock + Data,
        EmitProjectionReducer<T>:
            ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<T>, U, V, W, X, (), ()>,
    {
        if V8_FLAGS.wasm_shared.to_bool() {
            let flags =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_page_flags::<
                    T,
                    EmitProjectionReducer<T>,
                    U,
                    V,
                    W,
                    X,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    input,
                );
            let page_flags =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word_ptr_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(flags),
                    ConstOrV::<Word64, usize>::new(MemoryChunk::IN_SHARED_HEAP.to_usize()),
                );
            if *SharedFlag::to_bool(&type_.base.is_shared()) {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word_ptr_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word64, usize>::from_v(page_flags), ConstOrV::<Word64, usize>::new(0)), BranchHint::None), type_error, rt::zeroed!(tuple_0));
            } else {
                goto_if_not!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word_ptr_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word64, usize>::from_v(page_flags), ConstOrV::<Word64, usize>::new(0)), BranchHint::None), type_error);
            }
            // Wasm GC objects (structs/arrays) are currently never allocated in
            // read-only space. Verify this invariant to guard against future changes
            // where constant Wasm objects might be placed in RO space.
            // TSA_DCHECK is only usable in isolate-dependent code.
            if !PipelineData::isolate(<Assembler as Data>::data(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )))
            .is_null()
            {}
        }
    }

    /// {input} must already be non-i31.
    #[inline]
    pub unsafe fn build_check_indexed_struct_or_array<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        mut input: index::V<Object>,
        type_: CanonicalValueType,
        done: *mut Label<LabelBase<false, Object>>,
        type_error: *mut Label<LabelBase_2<false>>,
    ) where
        Assembler: GeneratingUnreachableOperations + CurrentBlock + NewBlock + Data,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: BranchAndBind
            + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + Resolve<Word32, u32>
            + LoadInstanceTypeField
            + LoadMapField
            + HeapConstant<WeakFixedArray>
            + LoadRootRegister
            + ShiftRightLogical
            + ReduceIfReachableWordBinop<Word64, index::V<Word64>>
            + Resolve<Word64, usize>
            + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
            + Goto
            + ReduceIfReachableShift<Word32, index::V<Word32>>
            + Load,
        EmitProjectionReducer<T>: ReduceOperationWith2ArgsWord32<
                index::V<Word32>,
                ExternalPointerTag,
                ReduceLoadExternalPointerContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            > + ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<T>, U, V, W, X, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<T>, X, U>,
    {
        let type_canonicalizer = get_type_canonicalizer();
        let is_descriptor = V8_FLAGS.wasm_merged_descriptors.to_bool()
            && TypeCanonicalizer::is_descriptor(type_canonicalizer, type_.ref_index());
        if is_descriptor {
            goto_if_not!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::has_instance_type(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>
                        )),
                        input,
                        instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
                        SharedFlag::new(false)
                    ),
                    BranchHint::None
                ),
                type_error
            );
            input = index::V::<Object>::from_v::<WasmCustomMap>(Self::unwrap_custom_map(this, input));
        }
        let object_map = Self::load_map(this, input);
        // Fetch the canonical-types array from isolate roots.
        let canonical_rtts =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<
                WeakFixedArray,
                { RootIndex::WasmCanonicalRtts as u16 },
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )));
        let cached_map = index::V::<Object>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
        >::load_field::<Any, T, EmitProjectionReducer<T>, U, V, W, X>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            index::V::<Object>::from_v::<WeakFixedArray>(canonical_rtts),
            &AccessBuilder::for_weak_fixed_array_slot(type_.ref_index().base.index as i32),
        ));
        let supertype_rtt = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::bitcast_word_ptr_to_tagged_map::<T, U, V, W, X>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word_ptr_bitwise_and(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::bitcast_tagged_to_word_ptr::<T, EmitProjectionReducer<T>, U, V, W, X>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), cached_map)), ConstOrV::<Word64, usize>::new(!WEAK_HEAP_OBJECT_MASK))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    index::V::<MaybeObject>::from_v::<Map>(object_map),
                    index::V::<MaybeObject>::from_v::<Map>(supertype_rtt),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<index::V<Object>>::from_u(input),
        );
        if type_.base.is_exact() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
                LabelBase_2<false>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                type_error,
                rt::zeroed!(tuple_0),
            );
            return;
        }
        if !is_descriptor {
            let instance_type = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as LoadInstanceTypeField>::load_instance_type_field(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), object_map);
            let expected_instance_type: InstanceType = match type_.base.ref_type_kind() {
                RefTypeKind::Struct => instance_types::WASM_STRUCT_TYPE,
                RefTypeKind::Array => instance_types::WASM_ARRAY_TYPE,
                RefTypeKind::Cont | RefTypeKind::Function | RefTypeKind::Other => unreachable!(),
            };
            goto_if_not!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>
                        )),
                        ConstOrV::<Word32, u32>::from_v(instance_type),
                        ConstOrV::<Word32, u32>::new(expected_instance_type as u32)
                    ),
                    BranchHint::None
                ),
                type_error
            );
        }
        let rtt_depth = TypeCanonicalizer::get_subtyping_depth_slow(type_canonicalizer, type_.ref_index());
        let type_info =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_wasm_type_info(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                object_map,
            );
        if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
            let supertypes_length =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::untag_smi_smi_2::<
                    T,
                    EmitProjectionReducer<T>,
                    U,
                    V,
                    W,
                    X,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    index::V::<Smi>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                    >::load(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>,
                        )),
                        type_info.base,
                        LoadOpKind::tagged_base().immutable(),
                        MemoryRepresentation::tagged_signed(),
                        offset_of!(WasmTypeInfo, supertypes_length) as i32,
                    )),
                );
            goto_if_not!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::uint32_less_than(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>
                        )),
                        ConstOrV::<Word32, u32>::new(rtt_depth as u32),
                        ConstOrV::<Word32, u32>::from_v(supertypes_length)
                    ),
                    BranchHint::None
                ),
                type_error
            );
        }
        let maybe_match = index::V::<Object>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
        >::load(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            type_info.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::tagged_pointer(),
            WasmTypeInfo::SUPERTYPES_OFFSET + TAGGED_SIZE * rtt_depth as i32,
        ));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    index::V::<MaybeObject>::from_v::<Object>(maybe_match),
                    index::V::<MaybeObject>::from_v::<Map>(supertype_rtt),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<index::V<Object>>::from_u(input),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            type_error,
            rt::zeroed!(tuple_0),
        );
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_float32<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        value: index::V<Object>,
        context: index::V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> index::V<Float32>
    where
        ScopedVar<Float32, Assembler>: rt::Destroy,
        Assembler: GeneratingUnreachableOperations + Bind + NewBlock + Data + OutputGraph + GraphZone + CurrentBlock,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            Resolve<Float32, f32>
                + Goto
                + Branch
                + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
                + Resolve<Word32, u32>
                + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
                + ReduceIfReachableShift<Word32, index::V<Word32>>
                + LoadMapField
                + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
                + HeapConstant<Map>
                + LoadRootRegister
                + ReduceIfReachableChange<Float64, FloatRepresentation, FloatRepresentation, index::V<Float64>>
                + Resolve<Float64, f64>
                + ShiftRightLogical
                + RelocatableWasmBuiltinCallTarget
                + SmiConstant
                + Call<AnyOrNone>
                + Load,
        EmitProjectionReducer<U>: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<U>, V, W, X, Y, (), ()>
            + ReduceOperationWith4ArgsWord32<
                index::V<Word32>,
                index::V<EagerFrameState>,
                ReduceDeoptimizeIfContinuation<U>,
                V,
                W,
                X,
                Y,
                (),
                (),
            > + ReduceOperationWith2ArgsWord32<
                index::V<Word32>,
                ExternalPointerTag,
                ReduceLoadExternalPointerContinuation<U>,
                V,
                W,
                X,
                Y,
                (),
                (),
            > + ReduceOperationWith5Args<
                index::V<Word32>,
                WordRepresentation,
                FloatRepresentation,
                ReduceChangeContinuation<U>,
                V,
                W,
                X,
                Y,
                (),
                (),
            >,
    {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        rt::object!(ScopedVar<Float32, Assembler>, result = ScopedVar::<Float32, Assembler>::construct_const_or_v::<f32, T>(this, ConstOrV::<Float32, f32>::from_v(index::V::<Float32>::invalid())));
        {
            let mut state =
                rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::is_smi(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), value), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // TODO(dlehmann,wasm-runtime): If `change_int32_to_float32(x)` is exactly
                    // equivalent to `TruncateFloat64ToFloat32(ChangeInt32ToFloat64(x))`, we
                    // could `TruncateFloat64ToFloat32(build_change_tagged_to_float64(x))` and
                    // get rid of this separate function, but I am not 100% sure whether that
                    // is a valid optimization so we conservatively keep it.
                    Var::<Float32, Assembler>::assign::<ConstOrV<Float32, f32>, T, List1>(
                        result as *mut Var<Float32, Assembler>,
                        ConstOrV::<Float32, f32>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                        >::change_int32_to_float32::<
                            U,
                            EmitProjectionReducer<U>,
                            V,
                            W,
                            X,
                            Y,
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                this as *mut WasmGraphBuilderBase<Assembler>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                            >::untag_smi_smi_2::<U, EmitProjectionReducer<U>, V, W, X, Y>(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                    this as *mut WasmGraphBuilderBase<Assembler>,
                                )),
                                index::V::<Smi>::cast::<Object>(value),
                            )),
                        )),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // A a shared wasm object could flow here, but we don't need to mark it as
                    // shared for TSAN purposes, because we already did so when it flowed into
                    // JS.
                    let map = Self::load_map(this, value);
                    // TODO(thibaudm): Handle map packing.
                    let is_heap_number = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::is_heap_number_map_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<Object>::from_v::<Map>(map));
                    if caller_frame_state.base.base.valid() {
                        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                        // are not Smi or HeapNumber to avoid calling conversion builtins
                        // that may throw (crbug.com/498709150).
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::deoptimize_if_not_deoptimize_reason::<U, EmitProjectionReducer<U>, V, W, X, Y>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), is_heap_number, caller_frame_state.value(), DeoptimizeReason::NotANumber, &FeedbackSource::new());
                        Var::<Float32, Assembler>::assign::<ConstOrV<Float32, f32>, T, List1>(
                            result as *mut Var<Float32, Assembler>,
                            ConstOrV::<Float32, f32>::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                            >::truncate_float64_to_float32(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                    this as *mut WasmGraphBuilderBase<Assembler>,
                                )),
                                ConstOrV::<Float64, f64>::from_v(Self::heap_number_to_float64::<U, V, W, X, Y>(
                                    this,
                                    index::V::<HeapNumber>::cast::<Object>(value),
                                )),
                            )),
                        );
                    } else {
                        {
                            let mut state = rt::room::<
                                ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>,
                            >();
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterface::<
                                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                                    >::control_flow_helper_bind_if(
                                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                            this as *mut WasmGraphBuilderBase<Assembler>,
                                        )),
                                        ConditionWithHint::new(is_heap_number, BranchHint::True),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    Var::<Float32, Assembler>::assign::<ConstOrV<Float32, f32>, T, List1>(
                                        result as *mut Var<Float32, Assembler>,
                                        ConstOrV::<Float32, f32>::from_v(AssemblerOpInterface::<
                                            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                                        >::truncate_float64_to_float32(
                                            rt::base_after::<AssemblerData, _, _>(
                                                WasmGraphBuilderBase::<Assembler>::asm(
                                                    this as *mut WasmGraphBuilderBase<Assembler>,
                                                ),
                                            ),
                                            ConstOrV::<Float64, f64>::from_v(Self::heap_number_to_float64::<
                                                U,
                                                V,
                                                W,
                                                X,
                                                Y,
                                            >(
                                                this,
                                                index::V::<HeapNumber>::cast::<Object>(value),
                                            )),
                                        )),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterface::<
                                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                                    >::control_flow_helper_bind_else(
                                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                            this as *mut WasmGraphBuilderBase<Assembler>,
                                        )),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    Var::<Float32, Assembler>::assign::<ConstOrV<Float32, f32>, T, List1>(
                                        result as *mut Var<Float32, Assembler>,
                                        ConstOrV::<Float32, f32>::from_v(AssemblerOpInterface::<
                                            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                                        >::truncate_float64_to_float32(
                                            rt::base_after::<AssemblerData, _, _>(
                                                WasmGraphBuilderBase::<Assembler>::asm(
                                                    this as *mut WasmGraphBuilderBase<Assembler>,
                                                ),
                                            ),
                                            ConstOrV::<Float64, f64>::from_op_index(Self::call_builtin::<
                                                Object,
                                                Context,
                                                WasmTaggedToFloat64Descriptor,
                                            >(
                                                this,
                                                builtin::WasmTaggedToFloat64,
                                                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                                                    OperatorProperty::NoProperties,
                                                ),
                                                value,
                                                context,
                                            )),
                                        )),
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Var::<Float32, Assembler>::to_float32_v::<T>(result as *const Var<Float32, Assembler>)
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_float64<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        value: index::V<Object>,
        context: index::V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> index::V<Float64>
    where
        ScopedVar<Float64, Assembler>: rt::Destroy,
        Assembler: GeneratingUnreachableOperations + Bind + NewBlock + Data + OutputGraph + GraphZone + CurrentBlock,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            Resolve<Float64, f64>
                + Goto
                + Branch
                + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
                + Resolve<Word32, u32>
                + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
                + ReduceIfReachableChange<Word32, WordRepresentation, FloatRepresentation, index::V<Word32>>
                + ReduceIfReachableShift<Word32, index::V<Word32>>
                + LoadMapField
                + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
                + HeapConstant<Map>
                + LoadRootRegister
                + ShiftRightLogical
                + RelocatableWasmBuiltinCallTarget
                + SmiConstant
                + Call<AnyOrNone>
                + Load,
        EmitProjectionReducer<U>: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<U>, V, W, X, Y, (), ()>
            + ReduceOperationWith4ArgsWord32<
                index::V<Word32>,
                index::V<EagerFrameState>,
                ReduceDeoptimizeIfContinuation<U>,
                V,
                W,
                X,
                Y,
                (),
                (),
            > + ReduceOperationWith2ArgsWord32<
                index::V<Word32>,
                ExternalPointerTag,
                ReduceLoadExternalPointerContinuation<U>,
                V,
                W,
                X,
                Y,
                (),
                (),
            >,
    {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        rt::object!(ScopedVar<Float64, Assembler>, result = ScopedVar::<Float64, Assembler>::construct_const_or_v::<f64, T>(this, ConstOrV::<Float64, f64>::from_v(index::V::<Float64>::invalid())));
        {
            let mut state =
                rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::is_smi(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), value), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Float64, Assembler>::assign::<ConstOrV<Float64, f64>, T, List1>(
                        result as *mut Var<Float64, Assembler>,
                        ConstOrV::<Float64, f64>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                        >::change_int32_to_float64(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                this as *mut WasmGraphBuilderBase<Assembler>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                            >::untag_smi_smi_2::<U, EmitProjectionReducer<U>, V, W, X, Y>(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                    this as *mut WasmGraphBuilderBase<Assembler>,
                                )),
                                index::V::<Smi>::cast::<Object>(value),
                            )),
                        )),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // A a shared wasm object could flow here, but we don't need to mark it as
                    // shared for TSAN purposes, because we already did so when it flowed into
                    // JS.
                    let map = Self::load_map(this, value);
                    // TODO(thibaudm): Handle map packing.
                    let is_heap_number = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::is_heap_number_map_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<Object>::from_v::<Map>(map));
                    if caller_frame_state.base.base.valid() {
                        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                        // are not Smi or HeapNumber to avoid calling conversion builtins
                        // that may throw (crbug.com/498709150).
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::deoptimize_if_not_deoptimize_reason::<U, EmitProjectionReducer<U>, V, W, X, Y>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), is_heap_number, caller_frame_state.value(), DeoptimizeReason::NotANumber, &FeedbackSource::new());
                        Var::<Float64, Assembler>::assign::<ConstOrV<Float64, f64>, T, List1>(
                            result as *mut Var<Float64, Assembler>,
                            ConstOrV::<Float64, f64>::from_v(Self::heap_number_to_float64::<U, V, W, X, Y>(
                                this,
                                index::V::<HeapNumber>::cast::<Object>(value),
                            )),
                        );
                    } else {
                        {
                            let mut state = rt::room::<
                                ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>,
                            >();
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterface::<
                                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                                    >::control_flow_helper_bind_if(
                                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                            this as *mut WasmGraphBuilderBase<Assembler>,
                                        )),
                                        ConditionWithHint::new(is_heap_number, BranchHint::True),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    Var::<Float64, Assembler>::assign::<ConstOrV<Float64, f64>, T, List1>(
                                        result as *mut Var<Float64, Assembler>,
                                        ConstOrV::<Float64, f64>::from_v(
                                            Self::heap_number_to_float64::<U, V, W, X, Y>(
                                                this,
                                                index::V::<HeapNumber>::cast::<Object>(value),
                                            ),
                                        ),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterface::<
                                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                                    >::control_flow_helper_bind_else(
                                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                            this as *mut WasmGraphBuilderBase<Assembler>,
                                        )),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    Var::<Float64, Assembler>::assign::<ConstOrV<Float64, f64>, T, List1>(
                                        result as *mut Var<Float64, Assembler>,
                                        ConstOrV::<Float64, f64>::from_op_index(Self::call_builtin::<
                                            Object,
                                            Context,
                                            WasmTaggedToFloat64Descriptor,
                                        >(
                                            this,
                                            builtin::WasmTaggedToFloat64,
                                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                                                OperatorProperty::NoProperties,
                                            ),
                                            value,
                                            context,
                                        )),
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Var::<Float64, Assembler>::to_float64_v::<T>(result as *const Var<Float64, Assembler>)
    }

    /// Converts a JS value to the appropriate Wasm value.
    /// If {caller_frame_state} is valid (i.e., when inlining JS-to-Wasm wrappers):
    /// - For i32/f32/f64: Eager deopt guard ensures the value is Smi or
    ///   HeapNumber, making the conversion trivially inlineable without calling
    ///   any builtin. (crbug.com/493307329)
    /// - For BigInt->i64: Eager deopt guard ensures the value is a BigInt,
    ///   preventing ToBigInt from running user JS (valueOf). Once the guard
    ///   passes, the BigIntToI64 builtin cannot throw (ToBigInt short-circuits
    ///   for BigInt inputs, and the conversion is modular truncation).
    ///   (crbug.com/498709150)
    #[inline]
    pub unsafe fn from_js<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        input: index::V<Object>,
        context: index::V<Context>,
        type_: CanonicalValueType,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> OptionalOpIndex
    where
        ScopedVar<Word32, Assembler>: rt::Destroy,
        ScopedVar<Float32, Assembler>: rt::Destroy,
        ScopedVar<Float64, Assembler>: rt::Destroy,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            TruncateJsPrimitiveToWord32OrDeopt
                + Resolve<Word32, u32>
                + Goto
                + Branch
                + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
                + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
                + ReduceIfReachableShift<Word32, index::V<Word32>>
                + RelocatableWasmBuiltinCallTarget
                + SmiConstant
                + Call<AnyOrNone>
                + ObjectIs
                + Resolve<Float32, f32>
                + LoadMapField
                + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
                + HeapConstant<Map>
                + LoadRootRegister
                + ReduceIfReachableChange<Float64, FloatRepresentation, FloatRepresentation, index::V<Float64>>
                + Resolve<Float64, f64>
                + ShiftRightLogical
                + ReduceIfReachableChange<Word32, WordRepresentation, FloatRepresentation, index::V<Word32>>
                + Word32Constant
                + BranchAndBind
                + HeapConstant<Null>
                + HeapConstant<WasmNull>
                + LoadInstanceTypeField
                + HeapConstant<WeakFixedArray>
                + ReduceIfReachableWordBinop<Word64, index::V<Word64>>
                + Resolve<Word64, usize>
                + LoadHeapNumberValue
                + ReduceIfReachableChange<Float64, FloatRepresentation, WordRepresentation, index::V<Float64>>
                + ReduceIfReachableComparison<index::V<Float64>, FloatRepresentation>
                + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>
                + ReduceIfReachableChange<Word64, WordRepresentation, WordRepresentation, index::V<Word64>>
                + Load
                + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>
                + PhiOpIndex<(), (), ()>,
        Assembler: GeneratingUnreachableOperations
            + Bind
            + NewBlock
            + GraphZone
            + CurrentBlock
            + OutputGraph
            + Data
            + PhaseZone,
        EmitProjectionReducer<U>: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<U>, V, W, X, Y, (), ()>
            + ReduceOperationWith4ArgsWord32<
                index::V<Word32>,
                index::V<EagerFrameState>,
                ReduceDeoptimizeIfContinuation<U>,
                V,
                W,
                X,
                Y,
                (),
                (),
            > + ReduceOperationWith2ArgsWord32<
                index::V<Word32>,
                ExternalPointerTag,
                ReduceLoadExternalPointerContinuation<U>,
                V,
                W,
                X,
                Y,
                (),
                (),
            > + ReduceOperation<ReduceLoadRootRegisterContinuation<U>, V, W, X, Y, (), ()>
            + ReduceOperation_2<ReduceUnreachableContinuation<U>, V, W, Y, (), ()>
            + ReduceOperationWith2Args<ExternalReference, ReduceConstantContinuation<U>, Y, V>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<U>, Y, V>
            + ReduceOperationWith5Args<
                index::V<Word32>,
                WordRepresentation,
                FloatRepresentation,
                ReduceChangeContinuation<U>,
                V,
                W,
                X,
                Y,
                (),
                (),
            >,
        Z: Asm_4<Assembler>,
        RequiredOptimizationReducer<T>: ReducePhi<(), ()>,
    {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::I32 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_int32::<T, U, V, W, X, Y>(
                            this,
                            input,
                            context,
                            caller_frame_state,
                        )
                        .base,
                    );
                }
                numeric_kind::I64 => {
                    // i64 values can only come from BigInt.
                    return OptionalOpIndex::from_op_index(Self::build_change_bigint_to_int64::<U, V, W, X, Y>(
                        this,
                        input,
                        context,
                        caller_frame_state,
                    ));
                }
                numeric_kind::F32 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_float32::<T, U, V, W, X, Y>(
                            this,
                            input,
                            context,
                            caller_frame_state,
                        )
                        .base,
                    );
                }
                numeric_kind::F64 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_float64::<T, U, V, W, X, Y>(
                            this,
                            input,
                            context,
                            caller_frame_state,
                        )
                        .base,
                    );
                }
                numeric_kind::S128 | numeric_kind::I8 | numeric_kind::I16 | numeric_kind::F16 => {
                    unreachable!();
                }
                _ => {}
            }
        }
        // When inlining JS-to-Wasm wrappers, can_inline_js_to_wasm_call() only
        // allows nullable, non-shared externref, so none of the paths below
        // that call runtime functions (which can throw) are reachable.
        // If can_inline_js_to_wasm_call() is ever extended to allow more reference
        // types, the throwing paths would need a frame state to support
        // lazy deopt on throw.
        if WASM_EXTERN_REF.base.eq_canonical_value_type(type_) {
            return OptionalOpIndex::from_op_index(input.base);
        }
        let mut want_extern = false;
        let mut want_any = false;
        let mut want_eq = false;
        let mut want_i31 = false;
        let mut want_struct = false;
        let mut want_array = false;
        let mut want_string = false;
        let mut want_none = false;
        let mut want_func = false;
        if type_.base.is_abstract_ref() {
            match type_.base.generic_kind() {
                generic_kind::EXTERN => {
                    want_extern = true;
                }
                generic_kind::STRING => {
                    want_string = true;
                }
                generic_kind::STRUCT => {
                    want_struct = true;
                }
                generic_kind::ARRAY => {
                    want_array = true;
                }
                generic_kind::I31 => {
                    want_i31 = true;
                }
                generic_kind::EQ => {
                    want_eq = true;
                }
                generic_kind::ANY => {
                    want_any = true;
                }
                generic_kind::NO_EXTERN | generic_kind::NO_FUNC | generic_kind::NONE => {
                    want_none = true;
                }
                generic_kind::FUNC => {
                    want_func = true;
                }
                generic_kind::VOID
                | generic_kind::TOP
                | generic_kind::BOTTOM
                | generic_kind::EXTERN_STRING
                | generic_kind::EXN
                | generic_kind::NO_EXN
                | generic_kind::NO_CONT
                | generic_kind::CONT
                | generic_kind::WAITQUEUE
                | generic_kind::NO_WAITQUEUE
                | generic_kind::STRING_VIEW_WTF8
                | generic_kind::STRING_VIEW_WTF16
                | generic_kind::STRING_VIEW_ITER => {
                    // If this is reached, then is_js_compatible_signature() is too
                    // permissive.
                    unreachable!();
                }
                _ => {}
            }
        }
        // Make sure ValueType fits in a Smi, for Runtime::WasmJSToWasmObject.
        // TODO(548685083): Add fast paths for function/continuation types?
        // TODO(manoskouk, jkummerow): Also implement descriptor support.
        if want_func
            || (type_.base.has_index()
                && ((!matches!(type_.base.ref_type_kind(), RefTypeKind::Struct)
                    && !matches!(type_.base.ref_type_kind(), RefTypeKind::Array))
                    || TypeCanonicalizer::has_descriptor(get_type_canonicalizer(), type_.ref_index())))
        {
            let mut t = rt::room!([OpIndex; 2]);
            *(&raw mut t as *mut OpIndex) = input.base;
            *(&raw mut t as *mut OpIndex).add(1) = <AssemblerOpInterface<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            > as SmiConstant>::smi_constant(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                Smi::from_int(type_.base.raw_bit_field() as i32),
            )
            .base;
            let inputs = initializer_list::<OpIndex>::of(&raw mut t);
            return OptionalOpIndex::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            >::wasm_call_runtime::<U, V, W, X, Y>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                <Assembler as PhaseZone>::phase_zone(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                FunctionId::WasmJSToWasmObject,
                inputs,
                context,
                CanThrow::new(true),
            ));
        }
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            type_error = Label::<LabelBase_2<false>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            runtime = Label::<LabelBase_2<false>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            process_smi = Label::<LabelBase_2<false>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            process_heap_number = Label::<LabelBase_2<false>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            unwrap_custom_map = Label::<LabelBase_2<false>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase<false, HeapObject>>,
            check_sharedness = Label::<LabelBase<false, HeapObject>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // We could skip the Smi check when {want_none}, but that case is not
        // relevant for real-world performance.
        {
            let mut state =
                rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::is_smi(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), input), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    if want_extern {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), done, &TupleV::<index::V<Object>>::from_u(input));
                    } else if want_any || want_eq || want_i31 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), done, &TupleV::<index::V<Object>>::from_u(input));
                    } else {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), type_error, rt::zeroed!(tuple_0));
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        // For non-nullable target types, only perform explicit null checks if
        // they're not implicitly handled by the instance type check later.
        if type_.base.is_nullable() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tagged_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<MaybeObject>::from_v::<Object>(input), index::V::<MaybeObject>::from_v::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<Null, { RootIndex::NullValue as u16 }>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>))))), BranchHint::None), done, &TupleV::<index::V<Object>>::from_u(if type_.base.use_wasm_null() { index::V::<Object>::from_v::<WasmNull>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<WasmNull, { RootIndex::WasmNull as u16 }>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)))) } else { input }));
        } else if want_any || want_extern {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tagged_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<MaybeObject>::from_v::<Object>(input), index::V::<MaybeObject>::from_v::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<Null, { RootIndex::NullValue as u16 }>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>))))), BranchHint::False), type_error, rt::zeroed!(tuple_0));
        }
        if want_none {
            // Null values have already been handled, anything else fails.
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
                LabelBase_2<false>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                type_error,
                rt::zeroed!(tuple_0),
            );
        } else if want_extern {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
                LabelBase<false, HeapObject>,
                *const TupleV<index::V<HeapObject>>,
                TupleV<index::V<HeapObject>>,
                TupleV<index::V<HeapObject>>,
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                check_sharedness,
                &TupleV::<index::V<HeapObject>>::from_u(index::V::<HeapObject>::cast::<Object>(input)),
            );
        } else if type_.base.has_index() {
            Self::build_check_indexed_struct_or_array::<U, V, W, X, Y>(this, input, type_, done, type_error);
        } else {
            let map = Self::load_map(this, input);
            let instance_type = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as LoadInstanceTypeField>::load_instance_type_field(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), map);
            if want_string {
                let is_str =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::uint32_less_than(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(instance_type),
                        ConstOrV::<Word32, u32>::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(is_str, BranchHint::True), done, &TupleV::<index::V<Object>>::from_u(input));
            }
            if want_struct || want_eq {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase<false, HeapObject>, *const TupleV<index::V<HeapObject>>, TupleV<index::V<HeapObject>>, TupleV<index::V<HeapObject>>, (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::<Word32, u32>::new(instance_types::WASM_STRUCT_TYPE as u32)), BranchHint::None), check_sharedness, &TupleV::<index::V<HeapObject>>::from_u(index::V::<HeapObject>::cast::<Object>(input)));
            }
            if want_array || want_eq {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase<false, HeapObject>, *const TupleV<index::V<HeapObject>>, TupleV<index::V<HeapObject>>, TupleV<index::V<HeapObject>>, (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::<Word32, u32>::new(instance_types::WASM_ARRAY_TYPE as u32)), BranchHint::None), check_sharedness, &TupleV::<index::V<HeapObject>>::from_u(index::V::<HeapObject>::cast::<Object>(input)));
            }
            if want_any || want_eq || want_i31 {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::<Word32, u32>::new(instance_types::HEAP_NUMBER_TYPE as u32)), BranchHint::None), process_heap_number, rt::zeroed!(tuple_0));
            }
            if V8_FLAGS.wasm_merged_descriptors.to_bool() && (want_any || want_eq || want_struct) {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::<Word32, u32>::new(instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as u32)), BranchHint::None), unwrap_custom_map, rt::zeroed!(tuple_0));
            }
            if want_any {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase<false, HeapObject>, *const TupleV<index::V<HeapObject>>, TupleV<index::V<HeapObject>>, TupleV<index::V<HeapObject>>, (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), check_sharedness, &TupleV::<index::V<HeapObject>>::from_u(index::V::<HeapObject>::cast::<Object>(input)));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), type_error, rt::zeroed!(tuple_0));
            }
        }
        let is_bound_698 = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), process_heap_number, SourceLocation::current_if_debug()).parts().0;
        if is_bound_698 {
            Self::canonicalize_heap_number::<Z, U, V, W, X, Y>(
                this,
                index::V::<HeapNumber>::cast::<Object>(input),
                done,
            );
            if want_any {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase<false, HeapObject>, *const TupleV<index::V<HeapObject>>, TupleV<index::V<HeapObject>>, TupleV<index::V<HeapObject>>, (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), check_sharedness, &TupleV::<index::V<HeapObject>>::from_u(index::V::<HeapObject>::cast::<Object>(input)));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), type_error, rt::zeroed!(tuple_0));
            }
        }
        let is_bound_707 = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), unwrap_custom_map, SourceLocation::current_if_debug()).parts().0;
        if is_bound_707 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
                LabelBase<false, HeapObject>,
                *const TupleV<index::V<HeapObject>>,
                TupleV<index::V<HeapObject>>,
                TupleV<index::V<HeapObject>>,
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                check_sharedness,
                &TupleV::<index::V<HeapObject>>::from_u_2::<index::V<WasmCustomMap>, WasmCustomMap>(
                    Self::unwrap_custom_map(this, input),
                ),
            );
        }
        let (is_bound_711, heap_obj) = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<LabelBase<false, HeapObject>, TupleBoolV<index::V<HeapObject>>, List1, T, T>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), check_sharedness, SourceLocation::current_if_debug()).parts();
        if is_bound_711 {
            if want_any || want_extern {
                if V8_FLAGS.wasm_shared.to_bool() && *SharedFlag::to_bool(&type_.base.is_shared()) {
                    Self::ensure_object_sharedness::<U, V, W, X, Y>(this, heap_obj, done, runtime);
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), done, &TupleV::<index::V<Object>>::from_u_2::<index::V<HeapObject>, HeapObject>(heap_obj));
                }
            } else {
                Self::check_wasm_object_sharedness::<U, V, W, X, Y>(this, heap_obj, type_, type_error);
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), done, &TupleV::<index::V<Object>>::from_u_2::<index::V<HeapObject>, HeapObject>(heap_obj));
            }
        }
        let is_bound_724 = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), runtime, SourceLocation::current_if_debug()).parts().0;
        if is_bound_724 {
            let mut t_2 = rt::room!([OpIndex; 2]);
            *(&raw mut t_2 as *mut OpIndex) = input.base;
            *(&raw mut t_2 as *mut OpIndex).add(1) = <AssemblerOpInterface<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            > as SmiConstant>::smi_constant(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                Smi::from_int(type_.base.raw_bit_field() as i32),
            )
            .base;
            let inputs = initializer_list::<OpIndex>::of(&raw mut t_2);
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
                LabelBase<false, Object>,
                *const TupleV<index::V<Object>>,
                TupleV<index::V<Object>>,
                TupleV<index::V<Object>>,
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                done,
                &TupleV::<index::V<Object>>::from_u_2::<OpIndex, OpIndex>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                >::wasm_call_runtime::<U, V, W, X, Y>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    <Assembler as PhaseZone>::phase_zone(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    FunctionId::WasmJSToWasmObject,
                    inputs,
                    context,
                    CanThrow::new(true),
                )),
            );
        }
        let is_bound_733 = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), type_error, SourceLocation::current_if_debug()).parts().0;
        if is_bound_733 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::wasm_call_runtime::<
                U,
                V,
                W,
                X,
                Y,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                <Assembler as PhaseZone>::phase_zone(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                FunctionId::WasmThrowJSTypeError,
                initializer_list::<OpIndex>::new(),
                context,
                CanThrow::new(true),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::unreachable::<
                U,
                EmitProjectionReducer<U>,
                V,
                W,
                Y,
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )));
        }
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<LabelBase<false, Object>, TupleBoolV<index::V<Object>>, List1, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), done, SourceLocation::current_if_debug()).parts().1;
        OptionalOpIndex::from_op_index(result.base)
    }

    #[inline]
    pub unsafe fn load_shared_function_info<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        js_function: index::V<Object>,
    ) -> index::V<SharedFunctionInfo>
    where
        Assembler: GeneratingUnreachableOperations,
        EmitProjectionReducer<T>: ReduceOperationWith2ArgsWord32<
                index::V<Word32>,
                ExternalPointerTag,
                ReduceLoadExternalPointerContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            >,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: ShiftRightLogical + Load,
    {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_field::<
            SharedFunctionInfo,
            T,
            EmitProjectionReducer<T>,
            U,
            V,
            W,
            X,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            js_function,
            &AccessBuilder::for_js_function_shared_function_info(),
        )
    }

    pub unsafe fn build_to_js_function_ref<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        ret_: index::V<WasmFuncRef>,
        context: index::V<Context>,
    ) -> index::V<Object>
    where
        ScopedVar<Object, Assembler>: rt::Destroy,
        Assembler: GeneratingUnreachableOperations + Bind + NewBlock + Data + GraphZone + CurrentBlock,
        EmitProjectionReducer<T>: ReduceOperationWith5ArgsOpIndexLoadOpKind<
                index::V<HeapObject>,
                index::V<Word64>,
                ReduceLoadTrustedPointerContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            > + ReduceOperationWith2Args<ExternalReference, ReduceConstantContinuation<T>, X, U>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            Goto
                + Branch
                + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
                + HeapConstant<Undefined>
                + LoadRootRegister
                + RelocatableWasmBuiltinCallTarget
                + SmiConstant
                + Call<AnyOrNone>
                + Load,
    {
        let internal =
            WasmGraphBuilderBase::<Assembler>::load_internal_function_from_func_ref::<
                List1,
                T,
                T,
                U,
                V,
                W,
                X,
                EmitProjectionReducer<T>,
            >(this as *mut WasmGraphBuilderBase<Assembler>, ret_, LoadOpKind::tagged_base().immutable());
        let maybe_external = index::V::<Object>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
        >::load(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            internal.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmInternalFunction, external) as i32,
        ));
        rt::object!(ScopedVar<Object, Assembler>, result = ScopedVar::<Object, Assembler>::construct_v::<Y>(this, index::V::<Object>::from_op_index(OpIndex::invalid())));
        {
            let mut state =
                rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tagged_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<MaybeObject>::from_v::<Object>(maybe_external), index::V::<MaybeObject>::from_v::<Undefined>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>))))), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, Assembler>::assign::<index::V<Object>, Y, List1>(
                        result as *mut Var<Object, Assembler>,
                        index::V::<Object>::from_op_index(Self::call_builtin::<
                            WasmInternalFunction,
                            Context,
                            WasmInternalFunctionCreateExternalDescriptor,
                        >(
                            this,
                            builtin::WasmInternalFunctionCreateExternal,
                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                            internal,
                            context,
                        )),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, Assembler>::assign::<index::V<Object>, Y, List1>(
                        result as *mut Var<Object, Assembler>,
                        maybe_external,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Var::<Object, Assembler>::to_object_v_2::<Y>(result as *const Var<Object, Assembler>)
    }

    pub unsafe fn to_js<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        ret_: OpIndex,
        type_: CanonicalValueType,
        context: index::V<Context>,
    ) -> index::V<Object>
    where
        ScopedVar<Number, Assembler>: rt::Destroy,
        ScopedVar<Object, Assembler>: rt::Destroy,
        Assembler: GeneratingUnreachableOperations
            + ReduceProjection
            + Bind
            + NewBlock
            + GraphZone
            + CurrentBlock
            + Data
            + PhaseZone,
        EmitProjectionReducer<T>: ReduceOperationWith5ArgsJsPrimitiveKind<
                index::V<Untagged>,
                ReduceConvertUntaggedToJSPrimitiveContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            > + ReduceOperationWith4ArgsWord<index::V<Word32>, ReduceOverflowCheckedBinopContinuation<T>, X, U>
            + ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<T>, U, V, W, X, (), ()>
            + ReduceOperationWith5ArgsOpIndexLoadOpKind<
                index::V<HeapObject>,
                index::V<Word64>,
                ReduceLoadTrustedPointerContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            > + ReduceOperation<ReduceLoadRootRegisterContinuation<T>, U, V, W, X, (), ()>
            + ReduceOperationWith2Args<ExternalReference, ReduceConstantContinuation<T>, X, U>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            Resolve<Word32, u32>
                + Goto
                + Branch
                + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>
                + RelocatableWasmBuiltinCallTarget
                + SmiConstant
                + Call<AnyOrNone>
                + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
                + HeapConstant<WasmNull>
                + LoadRootRegister
                + HeapConstant<Null>
                + HeapConstant<Undefined>
                + BranchAndBind
                + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
                + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
                + LoadInstanceTypeField
                + LoadMapField
                + Word32Constant
                + PhiOpIndex<(), (), ()>
                + Load,
        Z: Asm_4<Assembler>,
    {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::I32 => {
                    return index::V::<Object>::from_v::<Number>(
                        Self::build_change_int32_to_number::<T, U, V, W, X, Y>(
                            this,
                            index::V::<Word32>::from_op_index(ret_),
                        ),
                    );
                }
                numeric_kind::I64 => {
                    return index::V::<Object>::from_v::<BigInt>(
                        WasmGraphBuilderBase::<Assembler>::build_change_int64_to_bigint::<List1>(
                            this as *mut WasmGraphBuilderBase<Assembler>,
                            index::V::<Word64>::from_op_index(ret_),
                            StubCallMode::CallBuiltinPointer,
                        ),
                    );
                }
                numeric_kind::F32 => {
                    return index::V::<Object>::from_op_index(Self::call_builtin_op_index::<
                        WasmFloat32ToNumberDescriptor,
                    >(
                        this,
                        builtin::WasmFloat32ToNumber,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        ret_,
                    ));
                }
                numeric_kind::F64 => {
                    return index::V::<Object>::from_op_index(Self::call_builtin_op_index::<
                        WasmFloat64ToTaggedDescriptor,
                    >(
                        this,
                        builtin::WasmFloat64ToNumber,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        ret_,
                    ));
                }
                numeric_kind::S128 | numeric_kind::I8 | numeric_kind::I16 | numeric_kind::F16 => {
                    unreachable!();
                }
                _ => {}
            }
        }
        if matches!(type_.base.ref_type_kind(), RefTypeKind::Function) {
            // Function reference. Extract the external function.
            if type_.base.is_nullable() {
                rt::object!(ScopedVar<Object, Assembler>, result = ScopedVar::<Object, Assembler>::construct_v::<Y>(this, index::V::<Object>::from_op_index(OpIndex::invalid())));
                {
                    let mut state = rt::room::<
                        ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>,
                    >();
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tagged_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<MaybeObject>::from_op_index(ret_), index::V::<MaybeObject>::from_v::<WasmNull>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<WasmNull, { RootIndex::WasmNull as u16 }>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>))))), BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            Var::<Object, Assembler>::assign::<index::V<Object>, Y, List1>(
                                result as *mut Var<Object, Assembler>,
                                index::V::<Object>::from_v::<Null>(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                                >::load_root::<Null, { RootIndex::NullValue as u16 }>(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                        this as *mut WasmGraphBuilderBase<Assembler>,
                                    )),
                                )),
                            );
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            Var::<Object, Assembler>::assign::<index::V<Object>, Y, List1>(
                                result as *mut Var<Object, Assembler>,
                                Self::build_to_js_function_ref::<T, U, V, W, X, Y>(
                                    this,
                                    index::V::<WasmFuncRef>::cast_op_index(ret_),
                                    context,
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                return Var::<Object, Assembler>::to_object_v_2::<Y>(result as *const Var<Object, Assembler>);
            } else {
                // Non-nullable funcref.
                return Self::build_to_js_function_ref::<T, U, V, W, X, Y>(
                    this,
                    index::V::<WasmFuncRef>::cast_op_index(ret_),
                    context,
                );
            }
        }
        // Always null.
        if type_.base.is_none_type() {
            return index::V::from_v::<Null>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            >::load_root::<Null, { RootIndex::NullValue as u16 }>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
            ));
        }
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            runtime = Label::<LabelBase_2<false>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let is_abs = type_.base.is_abstract_ref();
        let is_any = is_abs && type_.base.generic_kind() == generic_kind::ANY;
        let is_eq = is_abs && type_.base.generic_kind() == generic_kind::EQ;
        let is_i31 = is_abs && type_.base.generic_kind() == generic_kind::I31;
        let is_struct = is_abs && type_.base.generic_kind() == generic_kind::STRUCT;
        let is_extern = is_abs && type_.base.generic_kind() == generic_kind::EXTERN;
        let can_be_smi = is_any || is_eq || is_i31 || is_extern;
        let can_be_shared_string = is_subtype_of(type_, WASM_SHARED_EXTERN_REF.base.to_canonical_value_type())
            || (*SharedFlag::to_bool(&type_.base.is_shared()) && is_any);
        let must_be_descriptor =
            type_.base.has_index() && TypeCanonicalizer::is_descriptor(get_type_canonicalizer(), type_.ref_index());
        let can_be_descriptor = must_be_descriptor || is_any || is_eq || is_struct;
        if can_be_smi {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::is_smi(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<Object>::from_op_index(ret_)), BranchHint::None), done, &TupleV::<index::V<Object>>::from_u_2::<OpIndex, OpIndex>(ret_));
        }
        if type_.base.is_nullable() && type_.base.use_wasm_null() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tagged_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<MaybeObject>::from_op_index(ret_), index::V::<MaybeObject>::from_v::<WasmNull>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<WasmNull, { RootIndex::WasmNull as u16 }>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>))))), BranchHint::None), done, &TupleV::<index::V<Object>>::from_u_2::<index::V<Null>, Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<Null, { RootIndex::NullValue as u16 }>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)))));
        }
        // If we don't need the instance type, the load will be eliminated.
        let instance_type = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as LoadInstanceTypeField>::load_instance_type_field(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as LoadMapField>::load_map_field(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<Object>::from_op_index(ret_), SharedFlag::new(false)));
        // We have to unshare shared strings before passing them to JS.
        if can_be_shared_string {
            let is_string =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::<Word32, u32>::from_v(<AssemblerOpInterface<
                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                    > as Word32Constant>::word32_constant(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>,
                        )),
                        instance_types::FIRST_NONSTRING_TYPE as i32,
                    )),
                );
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(is_string, BranchHint::None), runtime, rt::zeroed!(tuple_0));
        }
        // Indexed and generic types that could be a descriptor struct have to
        // check for {ret} being a descriptor, and load its JS wrapper if so.
        if V8_FLAGS.wasm_merged_descriptors.to_bool() && can_be_descriptor {
            if !must_be_descriptor {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if_not::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::<Word32, u32>::new(instance_types::WASM_CUSTOM_MAP_TYPE as u32)), BranchHint::None), done, &TupleV::<index::V<Object>>::from_u_2::<OpIndex, OpIndex>(ret_));
            }
            // At this point, it's guaranteed that {ret} is a WasmCustomMap.
            let maybe_wrapper = index::V::<HeapObject>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            >::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                ret_,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMap, js_wrapper) as i32,
            ));
            // The wrapper is lazily created on first use.
            let no_wrapper =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    index::V::<MaybeObject>::from_v::<HeapObject>(maybe_wrapper),
                    index::V::<MaybeObject>::from_v::<Null>(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                    >::load_root::<Null, { RootIndex::NullValue as u16 }>(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>,
                        )),
                    )),
                );
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(no_wrapper, BranchHint::False), runtime, rt::zeroed!(tuple_0));
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
                LabelBase<false, Object>,
                *const TupleV<index::V<Object>>,
                TupleV<index::V<Object>>,
                TupleV<index::V<Object>>,
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                done,
                &TupleV::<index::V<Object>>::from_u_2::<index::V<HeapObject>, HeapObject>(maybe_wrapper),
            );
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
                LabelBase<false, Object>,
                *const TupleV<index::V<Object>>,
                TupleV<index::V<Object>>,
                TupleV<index::V<Object>>,
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                done,
                &TupleV::<index::V<Object>>::from_u_2::<OpIndex, OpIndex>(ret_),
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            runtime,
            SourceLocation::current_if_debug(),
        )
        .parts();
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            done,
            &TupleV::<index::V<Object>>::from_u_2::<OpIndex, OpIndex>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            >::wasm_call_runtime::<T, U, V, W, X>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                <Assembler as PhaseZone>::phase_zone(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                FunctionId::WasmWasmToJSObject,
                initializer_list::of(&[ret_]),
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::no_context_constant(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                ),
                CanThrow::new(true),
            )),
        );
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<LabelBase<false, Object>, TupleBoolV<index::V<Object>>, List1, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), done, SourceLocation::current_if_debug()).parts().1;
        result
    }

    pub unsafe fn convert_wasm_results_to_js<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        returns: Vector<OpIndex>,
        js_context: index::V<Context>,
    ) -> index::V<Object>
    where
        ScopedVar<Number, Assembler>: rt::Destroy,
        ScopedVar<Object, Assembler>: rt::Destroy,
        Assembler: Data
            + GeneratingUnreachableOperations
            + ReduceProjection
            + Bind
            + NewBlock
            + GraphZone
            + CurrentBlock
            + PhaseZone,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            HeapConstant<Undefined>
                + LoadRootRegister
                + Resolve<Word32, u32>
                + Goto
                + Branch
                + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>
                + RelocatableWasmBuiltinCallTarget
                + SmiConstant
                + Call<AnyOrNone>
                + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
                + HeapConstant<WasmNull>
                + HeapConstant<Null>
                + BranchAndBind
                + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
                + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
                + LoadInstanceTypeField
                + LoadMapField
                + Word32Constant
                + PhiOpIndex<(), (), ()>
                + Load,
        EmitProjectionReducer<T>: ReduceOperationWith5ArgsJsPrimitiveKind<
                index::V<Untagged>,
                ReduceConvertUntaggedToJSPrimitiveContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            > + ReduceOperationWith4ArgsWord<index::V<Word32>, ReduceOverflowCheckedBinopContinuation<T>, X, U>
            + ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<T>, U, V, W, X, (), ()>
            + ReduceOperationWith5ArgsOpIndexLoadOpKind<
                index::V<HeapObject>,
                index::V<Word64>,
                ReduceLoadTrustedPointerContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            > + ReduceOperation<ReduceLoadRootRegisterContinuation<T>, U, V, W, X, (), ()>
            + ReduceOperationWith2Args<ExternalReference, ReduceConstantContinuation<T>, X, U>
            + ReduceOperationWith11Args<ReduceStoreContinuation<T>, U, V, W, X, (), ()>,
        Z: Asm_4<Assembler>,
    {
        if Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>) == 0 {
            index::V::<Object>::from_v::<Undefined>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            >::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
            ))
        } else if Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>)
            == 1
        {
            Self::to_js::<T, U, V, W, X, Y, Z>(
                this,
                *returns.index(0),
                Signature::<CanonicalValueType>::get_return((*this).sig as *const Signature<CanonicalValueType>, 0),
                js_context,
            )
        } else {
            // We currently cannot inline Wasm functions with multi-return.
            let return_count =
                Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>)
                    as i32;
            let size = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as SmiConstant>::smi_constant(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), Smi::from_int(return_count));
            let jsval = index::V::<Object>::from_v::<JSArray>(Self::build_call_allocate_js_array(
                this,
                index::V::<Number>::from_v::<Smi>(size),
                index::V::<Object>::from_v::<Context>(js_context),
            ));
            let fixed_array = index::V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            >::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                jsval.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(JSObject, elements) as i32,
            ));
            for i in 0..return_count {
                let value = Self::to_js::<T, U, V, W, X, Y, Z>(
                    this,
                    *returns.index(i as usize),
                    Signature::<CanonicalValueType>::get_return(
                        (*this).sig as *const Signature<CanonicalValueType>,
                        i as usize,
                    ),
                    js_context,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::store_fixed_array_element_i32::<T, U, V, W, X>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), fixed_array, i, value, WriteBarrierKind::FullWriteBarrier, false);
            }
            jsval
        }
    }
}

impl WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer> {
    /// Overload for the inlined JS-to-Wasm wrapper.
    /// Returns the result of the Wasm function converted to a JS value.
    pub unsafe fn build_js_to_wasm_wrapper_with_inlined_internal_function(
        this: *mut Self,
        inlined_internal_function: Handle<WasmInternalFunction>,
        mut js_context: V<Context>,
        arguments: ConstVector<OpIndex>,
        lazy_frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Any> {
        // JS-to-Wasm wrappers are compiled per isolate, so they can emit
        // isolate-dependent code.
        // All parameters are set if and only if we are inlining the wrapper.
        // We only need a `caller_frame_state` if there actually are arguments to
        // convert.
        let wasm_param_count =
            Signature::<CanonicalValueType>::parameter_count((*this).sig as *const Signature<CanonicalValueType>)
                as i32;
        check_eq_4!(
            (*this).is_inlining_into_js && wasm_param_count > 0,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ && wasm_param_count > 0 == caller_frame_state.valid()"
        );
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let mut js_closure = V::<JSFunction>::from_op_index(OpIndex::invalid());
        rt::object!(SmallVector<OpIndex, 16>, params = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_param_count as usize, rt::zeroed!(allocator<OpIndex>)));
        let param_offset: i32 = 1; // Skip the JS receiver.
        if (*this).is_inlining_into_js {
            // We only marked this call for inlining in Turbolev if the argument counts
            // matched already there.
            // Note that the JS `CallOp` in Turboshaft contains extra arguments at the
            // end (e.g. argument count, context), see `turbolev-graph-builder.cc`,
            // hence we `CHECK_GE` here.
            check_ge_4!(
                arguments.size(),
                wasm_param_count.wrapping_add(param_offset),
                c"arguments.size() >= wasm_param_count + param_offset"
            );
            // Prepare Param() nodes. Param() nodes can only be created once, so we
            // need to use the same nodes along all possible transformation paths.
            for i in 0..wasm_param_count {
                *<SmallVector<OpIndex, 16>>::index_mut(params, i as usize) =
                    *arguments.index((i + param_offset) as usize);
            }
        } else {
            // Create the js_closure and js_context parameters.
            js_closure = V::<JSFunction>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), Linkage::JS_CALL_CLOSURE_PARAM_INDEX, RegisterRepresentation::tagged(), std::ptr::null::<i8>()));
            js_context = V::<Context>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), Linkage::get_js_call_context_param_index(wasm_param_count.wrapping_add(1)), RegisterRepresentation::tagged(), std::ptr::null::<i8>()));
            // Prepare Param() nodes.
            for i in 0..wasm_param_count {
                *<SmallVector<OpIndex, 16>>::index_mut(params, i as usize) = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), i + param_offset, RegisterRepresentation::tagged(), std::ptr::null::<i8>());
            }
        }
        if !is_js_compatible_signature((*this).sig) {
            // Throw a type_error. Use the js_context of the calling JavaScript
            // function (passed as a parameter), such that the generated code is
            // js_context independent.
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                FunctionId::WasmThrowJSTypeError,
                initializer_list::<OpIndex>::new(),
                js_context,
                CanThrow::new(true),
            );
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )));
            return V::from_op_index(OpIndex::invalid());
        }
        // For standalone wrappers (shared across all exported functions with the same
        // signature), resolve `WasmInternalFunction` through `js_closure`
        // (`js_closure -> SharedFunctionInfo -> WasmExportedFunctionData ->
        // WasmInternalFunction`) before converting JS parameters. Emitting this
        // dependent load chain (including the `TrustedPointerTable` lookup) before
        // parameter conversion lets its latency overlap with conversion work while
        // keeping only a single `internal` pointer live across conversion builtin
        // calls (whereas hoisting `(target, implicit_arg)` would spill two values per
        // builtin call). All loaded fields are write-once, so hoisting across user JS
        // (`valueOf` / `toString`) is safe.
        let mut internal = OptionalV::<WasmInternalFunction>::new();
        if !(*this).is_inlining_into_js {
            let sfi = Self::load_shared_function_info::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(this, V::<Object>::from_v::<JSFunction>(js_closure));
            let function_data = V::<WasmFunctionData>::cast::<Object>(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_trusted_pointer::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    (),
                    (),
                    (),
                    (),
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::<HeapObject>::from_v::<SharedFunctionInfo>(sfi),
                    LoadOpKind::tagged_base().immutable(),
                    CppHeapPointerTagRange::new(WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG),
                    offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
                ),
            );
            internal = OptionalV::<WasmInternalFunction>::from_v(V::<WasmInternalFunction>::cast::<Object>(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_protected_pointer_field::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::<Object>::from_v::<WasmFunctionData>(function_data),
                    LoadOpKind::tagged_base().immutable(),
                    offset_of!(WasmFunctionData, protected_internal) as i32,
                ),
            ));
        }
        // Convert JS parameters to Wasm values.
        // instance_data
        let args_count = wasm_param_count.wrapping_add(1);
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(args_count as usize, rt::zeroed!(allocator<OpIndex>)));
        for i in 0..wasm_param_count {
            let arg = Self::from_js::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
                SelectLoweringReducerGraphEmitter,
            >(
                this,
                V::<Object>::from_op_index(*<SmallVector<OpIndex, 16>>::index_mut(params, i as usize)),
                js_context,
                Signature::<CanonicalValueType>::get_param(
                    (*this).sig as *const Signature<CanonicalValueType>,
                    i as usize,
                ),
                caller_frame_state,
            );
            if !arg.has_value() {
                return V::from_op_index(OpIndex::invalid());
            }
            *<SmallVector<OpIndex, 16>>::index_mut(args, (i + 1) as usize) = arg.value();
        }
        // Inline the Wasm function body, if possible.
        rt::object!(SmallVector<OpIndex, 1>, returns = <SmallVector<OpIndex, 1>>::construct_with_size::<{ INLINE_SIZE_1 }>(Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>), rt::zeroed!(allocator<OpIndex>)));
        let inlining_result = WasmBodyInliningResult::new();
        // If the Wasm function was not inlined, we need to call it. Even when we
        // don't inline the Wasm body, we may be inlining the wrapper. In that case,
        // the target Wasm function is statically known, so we can bake in its call
        // target and `implicit_arg` as constants instead of loading them through the
        // JS closure at runtime.
        if !inlining_result.success {
            let pair { first: target, second: implicit_arg } = if (*this).is_inlining_into_js {
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_function_target_and_implicit_arg_direct_handle::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), ()>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, DirectHandle::<WasmInternalFunction>::from_handle(inlined_internal_function))
            } else {
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_function_target_and_implicit_arg::<List1, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, internal.value())
            };
            *<SmallVector<OpIndex, 16>>::index_mut(args, 0) = implicit_arg.base;
            Self::build_call_wasm_from_wrapper(
                this,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                (*this).sig,
                target,
                vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args),
                vector_of::<SmallVector<OpIndex, 1>, OpIndex>(returns),
                lazy_frame_state,
                lazy_deopt_on_throw,
            );
        }
        // In either case (Wasm body was inlined or not), we need to convert the
        // result(s) to JavaScript value(s).
        V::from_v::<Object>(Self::convert_wasm_results_to_js::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
            (),
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            SelectLoweringReducerGraphEmitter,
        >(this, vector_of::<SmallVector<OpIndex, 1>, OpIndex>(returns), js_context))
    }

    pub unsafe fn build_wasm_stack_entry_wrapper(this: *mut Self) {
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let stack_metadata = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                0,
                RegisterRepresentation::word_ptr(),
                std::ptr::null::<i8>(),
            ),
        );
        let mut arg_buffer = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                1,
                RegisterRepresentation::word_ptr(),
                std::ptr::null::<i8>(),
            ),
        );
        let func_ref = V::<WasmFuncRef>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                stack_metadata.base,
                LoadOpKind::raw_aligned(),
                MemoryRepresentation::uncompressed_tagged_pointer(),
                StackMemory::func_ref_offset(),
            ),
        );
        // A a shared wasm object could flow here, but we don't need to mark it as
        // shared for TSAN purposes, because we already did so when it flowed into JS.
        Self::abort_if_not(
            this,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::has_instance_type(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<Object>::from_v::<WasmFuncRef>(func_ref),
                instance_types::WASM_FUNC_REF_TYPE,
                SharedFlag::new(false),
            ),
            AbortReason::UnexpectedInstanceType,
        );
        let pair { first: target, second: instance } = WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_function_target_and_implicit_arg::<List1, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::load_internal_function_from_func_ref::<List1, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), (), EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, func_ref, LoadOpKind::tagged_base().immutable()));
        let mut args = Zone::allocate_vector::<OpIndex>(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            1usize.wrapping_add(Signature::<CanonicalValueType>::parameter_count(
                (*this).sig as *const Signature<CanonicalValueType>,
            )),
        );
        *args.index(0) = instance.base;
        // Unpack continuation params.
        iterate_wasm_fx_arg_buffer_canonical_value_type(
            Signature::<CanonicalValueType>::parameters((*this).sig as *const Signature<CanonicalValueType>),
            FunctionRef::<unsafe fn(usize, usize, i32)>::new::<
                WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure,
            >(&WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure {
                this_: this,
                args: &raw mut args,
                arg_buffer: &raw mut arg_buffer,
            }),
        );
        let mut returns = Zone::allocate_vector::<OpIndex>(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>),
        );
        Self::build_call_wasm_from_wrapper(
            this,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            (*this).sig,
            target,
            args,
            returns,
            OptionalV::<LazyFrameState>::new(),
            LazyDeoptOnThrow::new(false),
        );
        let pair { first: size, second: alignment } = get_buffer_size_and_alignment_for::<CanonicalValueType>(
            Signature::<CanonicalValueType>::returns((*this).sig as *const Signature<CanonicalValueType>),
        );
        // The stack is not freed immediately on return, so the pointer stays valid
        // until its use in the parent stack.
        let mut result_buffer = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::stack_slot::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            size,
            (2 * SYSTEM_POINTER_SIZE).max(alignment),
            false,
        )
        .base;
        iterate_wasm_fx_arg_buffer_canonical_value_type(
            Signature::<CanonicalValueType>::returns((*this).sig as *const Signature<CanonicalValueType>),
            FunctionRef::<unsafe fn(usize, usize, i32)>::new::<
                WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2,
            >(&WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2 {
                this_: this,
                result_buffer: &raw mut result_buffer,
                returns: &raw mut returns,
            }),
        );
        Self::call_builtin_op_index::<WasmFXReturnDescriptor>(
            this,
            builtin::WasmFXReturn,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            result_buffer,
        );
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
        >::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )));
    }

    pub unsafe fn build_capi_call_wrapper(this: *mut Self) {
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        rt::object!(SmallVector<OpIndex, 8>, incoming_params = <SmallVector<OpIndex, 8>>::construct::<{ INLINE_SIZE_8 }>());
        // Instance.
        <SmallVector<OpIndex, 8>>::push_back(
            incoming_params,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                0,
                RegisterRepresentation::tagged(),
                std::ptr::null::<i8>(),
            ),
        );
        // Wasm parameters.
        let mut i: i32 = 0;
        while i < Signature::<CanonicalValueType>::parameter_count((*this).sig as *const Signature<CanonicalValueType>)
            as i32
        {
            <SmallVector<OpIndex, 8>>::push_back(incoming_params, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), i + 1, WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::representation_for(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, Signature::<CanonicalValueType>::get_param((*this).sig as *const Signature<CanonicalValueType>, i as usize).base), std::ptr::null::<i8>()));
            i += 1;
        }
        // Store arguments on our stack, then align the stack for calling to C.
        let mut param_bytes: i32 = 0;
        let range = Signature::<CanonicalValueType>::parameters((*this).sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range.begin(), range.end()) {
            param_bytes = param_bytes.wrapping_add(type_.base.value_kind_full_size());
        }
        let mut return_bytes: i32 = 0;
        let range_2 = Signature::<CanonicalValueType>::returns((*this).sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range_2.begin(), range_2.end()) {
            return_bytes = return_bytes.wrapping_add(type_.base.value_kind_full_size());
        }
        let stack_slot_bytes = param_bytes.max(return_bytes);
        let values = (if stack_slot_bytes == 0 { AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::int_ptr_constant_select_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), 0) } else { AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::stack_slot::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), stack_slot_bytes, DOUBLE_ALIGNMENT as i32, false) }).base;
        let mut offset: i32 = 0;
        {
            let mut i: usize = 0;
            while i < Signature::<CanonicalValueType>::parameter_count(
                (*this).sig as *const Signature<CanonicalValueType>,
            ) {
                let type_ =
                    Signature::<CanonicalValueType>::get_param((*this).sig as *const Signature<CanonicalValueType>, i);
                // Start from the parameter with index 1 to drop the instance_node.
                Self::safe_store(
                    this,
                    offset,
                    type_,
                    values,
                    *<SmallVector<OpIndex, 8>>::index_mut(incoming_params, i + 1),
                );
                offset = offset.wrapping_add(type_.base.value_kind_full_size());
                i += 1;
            }
        }
        let function_node =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<Object>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<Object>::from_op_index(*<SmallVector<OpIndex, 8>>::index_mut(incoming_params, 0)),
                offset_of!(WasmImportData, callable) as i32,
            );
        let shared = V::<HeapObject>::from_v::<SharedFunctionInfo>(Self::load_shared_function_info::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
            (),
        >(this, function_node));
        let function_data = V::<WasmFunctionData>::cast::<Object>(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_trusted_pointer::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                shared,
                LoadOpKind::tagged_base(),
                CppHeapPointerTagRange::new(WASM_CAPI_FUNCTION_DATA_TRUSTED_POINTER_TAG),
                offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
            ),
        );
        let host_data_foreign =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<Object>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<Object>::from_v::<WasmFunctionData>(function_data),
                offset_of!(WasmCapiFunctionData, embedder_data) as i32,
            );
        let c_entry_fp = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::isolate_field::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                IsolateFieldId::CEntryFP,
            ),
        );
        let fp_value = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::frame_pointer::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
        >::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )))
        .base;
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            c_entry_fp.base,
            fp_value,
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::uint_ptr(),
            WriteBarrierKind::NoWriteBarrier,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        let call_target = Self::build_load_call_target_from_exported_function_data(this, function_data);
        // Parameters: Address host_data_foreign, Address arguments.
        let mut host_sig = rt::room!(FixedSizeSignature<MachineType, 1, 2, 3>);
        {
            let mut t = rt::room!(FixedSizeSignature<MachineType, 1, 0, 1>);
            FixedSizeSignature0::<MachineType>::returns(&raw mut t, MachineType::Pointer());
            FixedSizeSignature::<MachineType, 1, 0, 1>::params_4(
                &raw mut host_sig,
                &raw mut t,
                MachineType::AnyTagged(),
                MachineType::Pointer(),
            );
        }
        let return_value =
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::call_c_op_index::<List1>(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                &raw mut host_sig as *const MachineSignature,
                call_target.base,
                initializer_list::of(&[host_data_foreign.base, values]),
            );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        &raw mut state,
                    );
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word_ptr_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Word64, usize>::from_op_index(return_value), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::int_ptr_constant_select_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), 0))), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let interface_descriptor = WasmRethrowExplicitContextDescriptor::new();
                    let call_descriptor = Linkage::get_stub_call_descriptor(AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw const interface_descriptor.base.base, StaticCallInterfaceDescriptor::<WasmRethrowExplicitContextDescriptor>::get_stack_parameter_count::<5, FirstInvalidRegisterHelper<5, 1>, FirstInvalidRegisterHelper<5, 2>, 2, FirstInvalidRegisterHelper<5, 3>, 3, FirstInvalidRegisterHelper<5, 4>, 4, FirstInvalidRegisterHelper_2<5>, 5, (), 0, StaticCallInterfaceDescriptor<WasmRethrowExplicitContextDescriptor>, { WasmRethrowExplicitContextDescriptor::MAX_REGISTER_PARAMS }>(), <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags), <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties), StubCallMode::CallBuiltinPointer);
                    let ts_call_descriptor = TSCallDescriptor::create(
                        call_descriptor,
                        CanThrow::new(true),
                        LazyDeoptOnThrow::new(false),
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        std::ptr::null::<JSWasmCallParameters>(),
                    );
                    let rethrow_call_target =
                        Self::get_target_for_builtin_call(this, builtin::WasmRethrowExplicitContext).base;
                    let context = V::<Context>::from_op_index(
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            )),
                            *<SmallVector<OpIndex, 8>>::index_mut(incoming_params, 0),
                            LoadOpKind::tagged_base(),
                            MemoryRepresentation::tagged_pointer(),
                            offset_of!(WasmImportData, native_context) as i32,
                        ),
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call::<AnyOrNone>(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        V::<CallTarget>::from_op_index(rethrow_call_target),
                        initializer_list::of(&[return_value, context.base]),
                        ts_call_descriptor,
                        OpEffects::new().can_call_anything(),
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )));
                }
                if bound != 0 {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let return_count =
            Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>);
        if return_count == 0 {
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return__2::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_i32_2(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    0,
                )
                .base,
            );
        } else {
            rt::object!(SmallVector<OpIndex, 8>, returns = <SmallVector<OpIndex, 8>>::construct_with_size::<{ INLINE_SIZE_8 }>(return_count, rt::zeroed!(allocator<OpIndex>)));
            offset = 0;
            for i in 0..return_count {
                let type_ =
                    Signature::<CanonicalValueType>::get_return((*this).sig as *const Signature<CanonicalValueType>, i);
                let val = Self::safe_load(this, values, offset, type_);
                *<SmallVector<OpIndex, 8>>::index_mut(returns, i) = val;
                offset = offset.wrapping_add(type_.base.value_kind_full_size());
            }
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return_word32_2::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_i32_2(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    0,
                ),
                vector_of::<SmallVector<OpIndex, 8>, OpIndex>(returns).to_op_index_vector(),
            );
        }
    }

    pub unsafe fn build_c_wasm_entry_wrapper(this: *mut Self) {
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let code_entry = V::<Word32>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                CWasmEntryParameters::CodeEntry as i32,
                RegisterRepresentation::word32(),
                std::ptr::null::<i8>(),
            ),
        );
        let object_ref = V::<Object>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                CWasmEntryParameters::ObjectRef as i32,
                RegisterRepresentation::tagged(),
                std::ptr::null::<i8>(),
            ),
        );
        let arg_buffer = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                CWasmEntryParameters::ArgumentsBuffer as i32,
                RegisterRepresentation::word_ptr(),
                std::ptr::null::<i8>(),
            ),
        );
        let c_entry_fp = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                CWasmEntryParameters::CEntryFp as i32,
                RegisterRepresentation::word_ptr(),
                std::ptr::null::<i8>(),
            ),
        );
        let fp_value = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::frame_pointer::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
        >::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )));
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            fp_value.base,
            c_entry_fp.base,
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::uint_ptr(),
            WriteBarrierKind::NoWriteBarrier,
            TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        let wasm_arg_count =
            Signature::<CanonicalValueType>::parameter_count((*this).sig as *const Signature<CanonicalValueType>);
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_arg_count.wrapping_add(1), rt::zeroed!(allocator<OpIndex>))); // +1 for instance.
        let mut pos: usize = 0;
        let instance_data = V::<WasmTrustedInstanceData>::cast::<Object>(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_trusted_pointer::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<HeapObject>::cast::<Object>(object_ref),
                LoadOpKind::tagged_base().immutable(),
                CppHeapPointerTagRange::new(WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG),
                offset_of!(WasmInstanceObject, trusted_data) as i32,
            ),
        );
        *<SmallVector<OpIndex, 16>>::index_mut(args, pos) = instance_data.base;
        pos = pos.wrapping_add(1);
        let mut offset: i32 = 0;
        let range = Signature::<CanonicalValueType>::parameters((*this).sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range.begin(), range.end()) {
            *<SmallVector<OpIndex, 16>>::index_mut(args, pos) = Self::safe_load(this, arg_buffer.base, offset, type_);
            pos = pos.wrapping_add(1);
            offset = offset.wrapping_add(type_.base.value_kind_full_size());
        }
        let descriptor = TSCallDescriptor::create(
            get_wasm_call_descriptor::<CanonicalValueType>(
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                (*this).sig as *const Signature<CanonicalValueType>,
                WasmCallKind::WasmIndirectFunction,
                false,
            ),
            CanThrow::new(true),
            LazyDeoptOnThrow::new(false),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let catch_block =
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ));
        let call: OpIndex = {
            let _scope = rt::scoped(CatchScopeImpl::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::new(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ),
                catch_block,
            ));
            let frame_state = OptionalV::<LazyFrameState>::nullopt();
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call_lazy_frame_state::<
                AnyOrNone,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<CallTarget>::from_v::<Word32>(code_entry),
                frame_state,
                vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(),
                descriptor,
                OpEffects::new().can_call_anything(),
            )
            .base
        };
        // Handle success: store the return value(s).
        let return_count =
            Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>);
        if return_count == 1 {
            Self::safe_store(
                this,
                0,
                Signature::<CanonicalValueType>::get_return((*this).sig as *const Signature<CanonicalValueType>, 0),
                arg_buffer.base,
                call,
            );
        } else if return_count > 1 {
            offset = 0;
            for i in 0..return_count {
                let type_ =
                    Signature::<CanonicalValueType>::get_return((*this).sig as *const Signature<CanonicalValueType>, i);
                let val = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::projection_any(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), V::<Any>::from_op_index(call), i as u16, WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::representation_for(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, type_.base)).base;
                Self::safe_store(this, offset, type_, arg_buffer.base, val);
                offset = offset.wrapping_add(type_.base.value_kind_full_size());
            }
        }
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return__2::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::int_ptr_constant_select_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), 0).base);
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            catch_block,
        );
        let exception = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::catch_block_begin_3(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return__2::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            exception.base,
        );
    }
}

impl WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer> {
    pub unsafe fn build_js_to_wasm_wrapper_with_inlined_internal_function(
        this: *mut Self,
        inlined_internal_function: Handle<WasmInternalFunction>,
        mut js_context: V<Context>,
        arguments: ConstVector<OpIndex>,
        lazy_frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Any> {
        // JS-to-Wasm wrappers are compiled per isolate, so they can emit
        // isolate-dependent code.
        // All parameters are set if and only if we are inlining the wrapper.
        // We only need a `caller_frame_state` if there actually are arguments to
        // convert.
        let wasm_param_count =
            Signature::<CanonicalValueType>::parameter_count((*this).sig as *const Signature<CanonicalValueType>)
                as i32;
        check_eq_4!(
            (*this).is_inlining_into_js && wasm_param_count > 0,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ && wasm_param_count > 0 == caller_frame_state.valid()"
        );
        AssemblerWasmInJSInliningReducer::bind(
            WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ),
            AssemblerWasmInJSInliningReducer::new_block(WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
        );
        let mut js_closure = V::<JSFunction>::from_op_index(OpIndex::invalid());
        rt::object!(SmallVector<OpIndex, 16>, params = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_param_count as usize, rt::zeroed!(allocator<OpIndex>)));
        let param_offset: i32 = 1; // Skip the JS receiver.
        if (*this).is_inlining_into_js {
            // We only marked this call for inlining in Turbolev if the argument counts
            // matched already there.
            // Note that the JS `CallOp` in Turboshaft contains extra arguments at the
            // end (e.g. argument count, context), see `turbolev-graph-builder.cc`,
            // hence we `CHECK_GE` here.
            check_ge_4!(
                arguments.size(),
                wasm_param_count.wrapping_add(param_offset),
                c"arguments.size() >= wasm_param_count + param_offset"
            );
            // Prepare Param() nodes. Param() nodes can only be created once, so we
            // need to use the same nodes along all possible transformation paths.
            for i in 0..wasm_param_count {
                *<SmallVector<OpIndex, 16>>::index_mut(params, i as usize) =
                    *arguments.index((i + param_offset) as usize);
            }
        } else {
            // Create the js_closure and js_context parameters.
            js_closure = V::<JSFunction>::from_op_index(
                AssemblerOpInterfaceWasmInJSInliningReducer::parameter_register_representation::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(
                        WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ),
                    ),
                    Linkage::JS_CALL_CLOSURE_PARAM_INDEX,
                    RegisterRepresentation::tagged(),
                    std::ptr::null::<i8>(),
                ),
            );
            js_context = V::<Context>::from_op_index(
                AssemblerOpInterfaceWasmInJSInliningReducer::parameter_register_representation::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(
                        WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ),
                    ),
                    Linkage::get_js_call_context_param_index(wasm_param_count.wrapping_add(1)),
                    RegisterRepresentation::tagged(),
                    std::ptr::null::<i8>(),
                ),
            );
            // Prepare Param() nodes.
            for i in 0..wasm_param_count {
                *<SmallVector<OpIndex, 16>>::index_mut(params, i as usize) =
                    AssemblerOpInterfaceWasmInJSInliningReducer::parameter_register_representation::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                        AssemblerWasmInJSInliningReducer,
                        GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                        WasmInJSInliningReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(
                            WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            ),
                        ),
                        i + param_offset,
                        RegisterRepresentation::tagged(),
                        std::ptr::null::<i8>(),
                    );
            }
        }
        if !is_js_compatible_signature((*this).sig) {
            // Throw a type_error. Use the js_context of the calling JavaScript
            // function (passed as a parameter), such that the generated code is
            // js_context independent.
            AssemblerOpInterfaceWasmInJSInliningReducer::wasm_call_runtime::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                WasmInJSInliningReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                AssemblerWasmInJSInliningReducer::phase_zone(
                    WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ),
                ),
                FunctionId::WasmThrowJSTypeError,
                initializer_list::<OpIndex>::new(),
                js_context,
                CanThrow::new(true),
            );
            AssemblerOpInterfaceWasmInJSInliningReducer::unreachable::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                WasmInJSInliningReducer,
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerWasmInJSInliningReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )));
            return V::from_op_index(OpIndex::invalid());
        }
        // For standalone wrappers (shared across all exported functions with the same
        // signature), resolve `WasmInternalFunction` through `js_closure`
        // (`js_closure -> SharedFunctionInfo -> WasmExportedFunctionData ->
        // WasmInternalFunction`) before converting JS parameters. Emitting this
        // dependent load chain (including the `TrustedPointerTable` lookup) before
        // parameter conversion lets its latency overlap with conversion work while
        // keeping only a single `internal` pointer live across conversion builtin
        // calls (whereas hoisting `(target, implicit_arg)` would spill two values per
        // builtin call). All loaded fields are write-once, so hoisting across user JS
        // (`valueOf` / `toString`) is safe.
        let mut internal = OptionalV::<WasmInternalFunction>::new();
        if !(*this).is_inlining_into_js {
            let sfi = Self::load_shared_function_info::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                WasmInJSInliningReducer,
            >(this, V::<Object>::from_v::<JSFunction>(js_closure));
            let function_data = V::<WasmFunctionData>::cast::<Object>(
                AssemblerOpInterfaceWasmInJSInliningReducer::load_trusted_pointer::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                >(
                    rt::base_after::<AssemblerData, _, _>(
                        WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ),
                    ),
                    V::<HeapObject>::from_v::<SharedFunctionInfo>(sfi),
                    LoadOpKind::tagged_base().immutable(),
                    CppHeapPointerTagRange::new(WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG),
                    offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
                ),
            );
            internal = OptionalV::<WasmInternalFunction>::from_v(V::<WasmInternalFunction>::cast::<Object>(
                AssemblerOpInterfaceWasmInJSInliningReducer::load_protected_pointer_field::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(
                        WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ),
                    ),
                    V::<Object>::from_v::<WasmFunctionData>(function_data),
                    LoadOpKind::tagged_base().immutable(),
                    offset_of!(WasmFunctionData, protected_internal) as i32,
                ),
            ));
        }
        // Convert JS parameters to Wasm values.
        // instance_data
        let args_count = wasm_param_count.wrapping_add(1);
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(args_count as usize, rt::zeroed!(allocator<OpIndex>)));
        for i in 0..wasm_param_count {
            let arg = Self::from_js::<
                WasmInJSInliningReducer,
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                WasmInJSInliningReducer,
                GraphVisitor<WasmInJSInliningReducer>,
            >(
                this,
                V::<Object>::from_op_index(*<SmallVector<OpIndex, 16>>::index_mut(params, i as usize)),
                js_context,
                Signature::<CanonicalValueType>::get_param(
                    (*this).sig as *const Signature<CanonicalValueType>,
                    i as usize,
                ),
                caller_frame_state,
            );
            if !arg.has_value() {
                return V::from_op_index(OpIndex::invalid());
            }
            *<SmallVector<OpIndex, 16>>::index_mut(args, (i + 1) as usize) = arg.value();
        }
        // Inline the Wasm function body, if possible.
        rt::object!(SmallVector<OpIndex, 1>, returns = <SmallVector<OpIndex, 1>>::construct_with_size::<{ INLINE_SIZE_1 }>(Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>), rt::zeroed!(allocator<OpIndex>)));
        let mut inlining_result = WasmBodyInliningResult::new();
        if __optional_storage_base::<WasmInlinedFunctionData, OptionalDestructBaseTrue<WasmInlinedFunctionData>>::has_value_2(&raw const (*this).inlined_function_data.base.base.base.base.base) {
            check_3!(V8_FLAGS.wasm_in_js_inlining_body, c"v8_flags.wasm_in_js_inlining_body");
            *<SmallVector<OpIndex, 16>>::index_mut(args, 0) = AssemblerOpInterfaceWasmInJSInliningReducer::wasm_instance_data::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>, AssemblerWasmInJSInliningReducer, GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, WasmInJSInliningReducer>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>))).base;
            inlining_result = WasmInJSInliningReducer::try_inline_wasm_body(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)), optional::<WasmInlinedFunctionData>::value_mut_2(&raw mut (*this).inlined_function_data), vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(), lazy_deopt_on_throw);
            // If the body inlining traps unconditionally (e.g., due to an
            // unreachable) no need to produce/convert a result.
            if AssemblerWasmInJSInliningReducer::generating_unreachable_operations(WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)) {
                return V::from_op_index(OpIndex::invalid());
            } else if inlining_result.result.base.base.valid() {
                *<SmallVector<OpIndex, 1>>::index_mut(returns, 0) = inlining_result.result.value().base;
            }
        }
        // If the Wasm function was not inlined, we need to call it. Even when we
        // don't inline the Wasm body, we may be inlining the wrapper. In that case,
        // the target Wasm function is statically known, so we can bake in its call
        // target and `implicit_arg` as constants instead of loading them through the
        // JS closure at runtime.
        if !inlining_result.success {
            let pair { first: target, second: implicit_arg } = if (*this).is_inlining_into_js {
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::build_function_target_and_implicit_arg_direct_handle::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>, WasmInJSInliningReducer, AssemblerWasmInJSInliningReducer>(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>, DirectHandle::<WasmInternalFunction>::from_handle(inlined_internal_function))
            } else {
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::build_function_target_and_implicit_arg::<
                    List1,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>, internal.value())
            };
            *<SmallVector<OpIndex, 16>>::index_mut(args, 0) = implicit_arg.base;
            Self::build_call_wasm_from_wrapper(
                this,
                AssemblerWasmInJSInliningReducer::phase_zone(
                    WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ),
                ),
                (*this).sig,
                target,
                vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args),
                vector_of::<SmallVector<OpIndex, 1>, OpIndex>(returns),
                lazy_frame_state,
                lazy_deopt_on_throw,
            );
        }
        // In either case (Wasm body was inlined or not), we need to convert the
        // result(s) to JavaScript value(s).
        V::from_v::<Object>(Self::convert_wasm_results_to_js::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            AssemblerWasmInJSInliningReducer,
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            WasmInJSInliningReducer,
            WasmInJSInliningReducer,
            GraphVisitor<WasmInJSInliningReducer>,
        >(this, vector_of::<SmallVector<OpIndex, 1>, OpIndex>(returns), js_context))
    }
}
