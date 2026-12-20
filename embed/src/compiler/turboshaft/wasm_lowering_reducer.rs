// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-lowering-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/wasm_lowering_reducer.rs, or alone.

use super::*;
use crate::src::base::logging::unreachable;
use crate::src::compiler::turboshaft::assembler::ShiftRightLogical;
use crate::src::compiler::turboshaft::machine_optimization_reducer::Shift;

impl<Next: Copy> WasmLoweringReducer<Next> {
    #[inline]
    pub unsafe fn reduce_wasm_type_check_abstract<T: Copy, U: Copy>(
        this: *mut Self,
        object: V<Object>,
        config: WasmTypeCheckConfig,
    ) -> V<Word32>
    where
        T: NewBlock + GeneratingUnreachableOperations + CurrentBlock + Bind,
        Self: Asm<T> + RejectNonWasmObject,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: IsNull
            + Word32Constant
            + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
            + Resolve<Word32, u32>
            + ReduceIfReachableWordBinop<Word32, V<Word32>>
            + BranchAndBind
            + ReduceIfReachableWordBinop<Word64, V<Word64>>
            + Resolve<Word64, usize>
            + BitcastTaggedToWordPtr<(), (), (), (), (), ()>
            + Load
            + ReduceIfReachableComparison<V<Word64>, WordRepresentation>
            + LoadExternalPointer<(), (), (), (), (), ()>
            + ShiftRightLogical
            + Goto
            + LoadInstanceTypeField
            + LoadMapField
            + PhiOpIndex<(), (), ()>,
    {
        let object_can_be_i31 = config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::EXTERN);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base =
            SharedFlag::new(V8_FLAGS.wasm_shared.to_bool() && *SharedFlag::to_bool(&config.from.base.is_shared()));
        let mut result = V::<Word32>::new();
        rt::object!(
            Label<LabelBase<false, Word32>>,
            end_label = Label::<LabelBase<false, Word32>>::construct_assembler::<
                T,
                GraphVisitor<WasmLoweringReducer<Next>>,
            >(
                <Self as Asm<T>>::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
            )
        );
        let to_kind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check. They need no control flow.
            if is_null_kind(to_kind) {
                result = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as IsNull>::is_null(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    object,
                    config.from,
                );
                break 'once;
            }
            let only_needs_not_smi_check = !config.to.base.can_be_i31()
                && is_heap_subtype_of(config.from.as_non_i31().heap_type(), config.to.heap_type(), (*this).module);
            // Null checks performed by any other type check need control flow. We can
            // skip the null check if success is determined by a Smi check.
            if config.from.base.is_nullable()
                && !WASM_REF_I31.base.eq(config.to)
                && !(only_needs_not_smi_check && config.to.base.is_nullable())
            {
                let result_2: i32 = if config.to.base.is_nullable() { 1 } else { 0 };
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    U,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConditionWithHint::new(
                        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as IsNull>::is_null(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                            config.from,
                        ),
                        BranchHint::False,
                    ),
                    end_label,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(<AssemblerOpInterface<
                        ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                    > as Word32Constant>::word32_constant(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        result_2,
                    )),
                );
            }
            // i31 is special in that the Smi check is the last thing to do.
            if to_kind == generic_kind::I31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                result = if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::is_smi(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        object,
                    )
                } else {
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Constant>::word32_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), 0)
                };
                break 'once;
            }
            if only_needs_not_smi_check {
                result = if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        >::is_smi(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                        )),
                        ConstOrV::<Word32, u32>::new(0),
                    )
                } else {
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Constant>::word32_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), 1)
                };
                break 'once;
            }
            if object_can_be_i31 {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    U,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::is_smi(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                        ),
                        BranchHint::False,
                    ),
                    end_label,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(if config.to.base.can_be_i31() { 1 } else { 0 }),
                );
            }
            if to_kind == generic_kind::EQ {
                Self::reject_shared_wasm_objects_if_unshared::<T, U>(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    end_label,
                );
                // TODO(jkummerow): Here and elsewhere in this file, use
                // {LoadImmutableMapField} whenever the input is guaranteed to be a
                // Wasm object (i.e. not a string).
                <Self as RejectNonWasmObject>::reject_non_wasm_object(
                    this,
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_map_field(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        V::<Object>::from_v::<HeapObject>(V::<HeapObject>::cast::<Object>(object)),
                        SharedFlag::new(false),
                    ),
                    end_label,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    U,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    end_label,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                break 'once;
            }
            if to_kind == generic_kind::ARRAY {
                Self::reject_shared_wasm_objects_if_unshared::<T, U>(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    end_label,
                );
                result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    object,
                    instance_types::WASM_ARRAY_TYPE,
                    shared_base,
                );
                break 'once;
            }
            if to_kind == generic_kind::STRUCT {
                Self::reject_shared_wasm_objects_if_unshared::<T, U>(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    end_label,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    U,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::has_instance_type(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                            instance_types::WASM_STRUCT_TYPE,
                            shared_base,
                        ),
                        BranchHint::True,
                    ),
                    end_label,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                // Only the first access to an object needs to set the right
                // right {shared_base} as long as that's only used for TSan, but let's
                // be consistent and future-proof.
                result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    object,
                    instance_types::WASM_CUSTOM_MAP_TYPE,
                    shared_base,
                );
                break 'once;
            }
            if to_kind == generic_kind::STRING || to_kind == generic_kind::EXTERN_STRING {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                            shared_base,
                        ),
                    );
                result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::<Word32, u32>::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                );
                break 'once;
            }
            unreachable!();
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
            LabelBase<false, Word32>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            U,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            end_label,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(result),
        );
        let final_result =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind::<
                LabelBase<false, Word32>,
                TupleBoolV<V<Word32>>,
                U,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                end_label,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        final_result
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast_abstract<T: Copy, U: Copy>(
        this: *mut Self,
        object: V<Object>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object>
    where
        T: NewBlock + GeneratingUnreachableOperations + CurrentBlock + Bind,
        Self: Asm<T> + TrapOnNonWasmObject,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableTrapIf
            + Resolve<Word32, u32>
            + IsNull
            + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
            + ReduceIfReachableWordBinop<Word32, V<Word32>>
            + Word32Constant
            + ReduceIfReachableWordBinop<Word64, V<Word64>>
            + Resolve<Word64, usize>
            + BitcastTaggedToWordPtr<(), (), (), (), (), ()>
            + Load
            + ReduceIfReachableComparison<V<Word64>, WordRepresentation>
            + LoadExternalPointer<(), (), (), (), (), ()>
            + ShiftRightLogical
            + LoadInstanceTypeField
            + LoadMapField
            + Goto
            + BranchAndBind,
    {
        let object_can_be_i31 = config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::EXTERN);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base =
            SharedFlag::new(V8_FLAGS.wasm_shared.to_bool() && *SharedFlag::to_bool(&config.from.base.is_shared()));
        rt::object!(
            Label<LabelBase_2<false>>,
            end_label = Label::<LabelBase_2<false>>::construct_assembler::<T, GraphVisitor<WasmLoweringReducer<Next>>>(
                <Self as Asm<T>>::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let to_kind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check.
            if is_null_kind(to_kind) {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as IsNull>::is_null(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                            config.from,
                        ),
                    ),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                break 'once;
            }
            let only_needs_not_smi_check = !config.to.base.can_be_i31()
                && is_heap_subtype_of(config.from.as_non_i31().heap_type(), config.to.heap_type(), (*this).module);
            // Null checks performed by any other type cast can only be skipped if
            // a Smi check is the only operation we'll need.
            if config.from.base.is_nullable()
                && !WASM_REF_I31.base.eq(config.to)
                && !(only_needs_not_smi_check && config.to.base.is_nullable())
            {
                let is_null = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as IsNull>::is_null(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    object,
                    config.from,
                );
                if config.to.base.is_nullable() {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
                        LabelBase_2<false>,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        ConditionWithHint::new(is_null, BranchHint::False),
                        end_label,
                        rt::zeroed!(tuple_0),
                    );
                } else if !V8_FLAGS.wasm_skip_null_checks.to_bool() {
                    // TODO(jkummerow): Consider using a trapping map load instead, and
                    // adjusting its message to be "illegal cast" instead of "null deref".
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_eager_frame_state(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(is_null),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                }
            }
            if to_kind == generic_kind::I31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                let success: V<Word32> = if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::is_smi(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        object,
                    )
                } else {
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Constant>::word32_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), 0)
                };
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(success),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                break 'once;
            }
            if only_needs_not_smi_check {
                if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_eager_frame_state(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        >::is_smi(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                        )),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                }
                break 'once;
            }
            if object_can_be_i31 {
                if config.to.base.can_be_i31() {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
                        LabelBase_2<false>,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::is_smi(
                                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                                object,
                            ),
                            BranchHint::False,
                        ),
                        end_label,
                        rt::zeroed!(tuple_0),
                    );
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_eager_frame_state(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        >::is_smi(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                        )),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                }
            }
            if to_kind == generic_kind::EQ {
                Self::trap_on_shared_wasm_objects_if_unshared::<T, U>(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    frame_state,
                );
                <Self as TrapOnNonWasmObject>::trap_on_non_wasm_object(
                    this,
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_map_field(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        V::<Object>::from_v::<HeapObject>(V::<HeapObject>::cast::<Object>(object)),
                        shared_base,
                    ),
                    frame_state,
                );
                break 'once;
            }
            if to_kind == generic_kind::ARRAY {
                Self::trap_on_shared_wasm_objects_if_unshared::<T, U>(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    frame_state,
                );
                // Same as above.
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::has_instance_type(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                            instance_types::WASM_ARRAY_TYPE,
                            shared_base,
                        ),
                    ),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                break 'once;
            }
            if to_kind == generic_kind::STRUCT {
                Self::trap_on_shared_wasm_objects_if_unshared::<T, U>(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    frame_state,
                );
                rt::object!(
                    Label<LabelBase_2<false>>,
                    fallthrough =
                        Label::<LabelBase_2<false>>::construct_assembler::<T, GraphVisitor<WasmLoweringReducer<Next>>>(
                            <Self as Asm<T>>::asm(this),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
                    LabelBase_2<false>,
                    tuple_0,
                    tuple_0,
                    tuple_0,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::has_instance_type(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                            instance_types::WASM_STRUCT_TYPE,
                            shared_base,
                        ),
                        BranchHint::True,
                    ),
                    fallthrough,
                    rt::zeroed!(tuple_0),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::has_instance_type(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                            instance_types::WASM_CUSTOM_MAP_TYPE,
                            shared_base,
                        ),
                    ),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
                    LabelBase_2<false>,
                    tuple_0,
                    tuple_0,
                    tuple_0,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    fallthrough,
                    rt::zeroed!(tuple_0),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    fallthrough,
                    SourceLocation::current_if_debug(),
                )
                .parts();
                break 'once;
            }
            if to_kind == generic_kind::STRING || to_kind == generic_kind::EXTERN_STRING {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                            shared_base,
                        ),
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::uint32_less_than(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::<Word32, u32>::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                        ),
                    ),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                break 'once;
            }
            unreachable!();
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), end_label, rt::zeroed!(tuple_0));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            end_label,
            SourceLocation::current_if_debug(),
        )
        .parts();
        object
    }

    #[inline]
    pub unsafe fn lower_global_set_or_get<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        instance: index::V<WasmTrustedInstanceData>,
        value: index::V<Any>,
        global: *const WasmGlobal,
        mode: WasmLoweringReducerGlobalMode,
    ) -> OpIndex
    where
        Self: Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>
            + Resolve<Word32, u32>
            + IntPtrConstant
            + Word32Constant
            + Shift<()>
            + Load,
        T: GeneratingUnreachableOperations + Data,
        EmitProjectionReducer<V>: ReduceOperationWith7Args<ReduceLoadContinuation<V>, W, X, Y, X, (), ()>
            + ReduceOperationWith2Args<ConstantOpStorage, ReduceConstantContinuation<V>, X, W>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<V>, X, W>
            + ReduceOperationWith11Args<ReduceStoreContinuation<V>, W, X, Y, X, (), ()>,
    {
        let is_mutable = (*global).mutability;
        if is_mutable && (*global).imported {
            let buffers = index::V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            >::load(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET as i32,
            ));
            let offsets = index::V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            >::load(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET as i32,
            ));
            let buffer = index::V::<Union<ByteArray, FixedArray>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            >::load(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                buffers.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::any_tagged(),
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                    (*global).mutable_imported_global_index as i32,
                ),
            ));
            let offset_from_tagged_buffer =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::change_uint32_to_uint_ptr(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    index::V::<Word32>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                    >::load_optional_op_index::<EmitProjectionReducer<V>, V, W, X, Y, X>(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        offsets.base,
                        OptionalOpIndex::from_op_index(OpIndex::invalid()),
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::uint32(),
                        FixedUInt32Array::offset_of_element_at((*global).mutable_imported_global_index as i32),
                        0,
                    )),
                );
            // Note: We need to use `{Load,Store}Op::Kind::tagged_base()` below for
            // correct typing, but that automatically subtracts `HEAP_OBJECT_TAG` so we
            // explicitly add it back as immediate offset.
            // This results in a more compact memory operand (no immediate).
            if matches!(mode, WasmLoweringReducerGlobalMode::Load) {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_optional_op_index::<
                    EmitProjectionReducer<V>,
                    V,
                    W,
                    X,
                    Y,
                    X,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    buffer.base,
                    OptionalOpIndex::from_op_index(offset_from_tagged_buffer.base),
                    LoadOpKind::tagged_base(),
                    Self::representation_for(this, (*global).type_, true),
                    HEAP_OBJECT_TAG,
                    0,
                );
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::store_optional_op_index::<
                    EmitProjectionReducer<V>,
                    (),
                    V,
                    W,
                    X,
                    Y,
                    X,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    buffer.base,
                    OptionalOpIndex::from_op_index(offset_from_tagged_buffer.base),
                    value.base,
                    LoadOpKind::tagged_base(),
                    Self::representation_for(this, (*global).type_, true),
                    if (*global).type_.base.is_ref() {
                        WriteBarrierKind::FullWriteBarrier
                    } else {
                        WriteBarrierKind::NoWriteBarrier
                    },
                    HEAP_OBJECT_TAG,
                    0,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
            }
            OpIndex::invalid()
        } else if (*global).type_.base.is_ref() {
            let buffer = index::V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            >::load(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::TAGGED_GLOBALS_BUFFER_OFFSET as i32,
            ));
            let offset =
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(*(*global).index_in_buffer() as i32);
            if matches!(mode, WasmLoweringReducerGlobalMode::Load) {
                let mut load_kind = LoadOpKind::tagged_base();
                if !is_mutable {
                    load_kind = load_kind.immutable();
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    buffer.base,
                    load_kind,
                    MemoryRepresentation::any_tagged(),
                    offset,
                )
            } else {
                // TODO(jkummerow): Set {WriteBarrierKind::PointerWriteBarrier} when
                // we know that {value} cannot be a Smi.
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::store_i32::<
                    EmitProjectionReducer<V>,
                    (),
                    V,
                    W,
                    X,
                    Y,
                    X,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    buffer.base,
                    value.base,
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    WriteBarrierKind::FullWriteBarrier,
                    offset,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
                OpIndex::invalid()
            }
        } else {
            let buffer = index::V::<ByteArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            >::load(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::UNTAGGED_GLOBALS_BUFFER_OFFSET as i32,
            ));
            let offset = <PrimitiveArrayBase<ByteArray, u8>>::offset_of_element_at(*(*global).index_in_buffer() as i32);
            if matches!(mode, WasmLoweringReducerGlobalMode::Load) {
                let mut load_kind = LoadOpKind::tagged_base();
                if !is_mutable {
                    load_kind = load_kind.immutable();
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    buffer.base,
                    load_kind,
                    Self::representation_for(this, (*global).type_, true),
                    offset,
                )
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::store_i32::<
                    EmitProjectionReducer<V>,
                    (),
                    V,
                    W,
                    X,
                    Y,
                    X,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    buffer.base,
                    value.base,
                    LoadOpKind::tagged_base(),
                    Self::representation_for(this, (*global).type_, true),
                    WriteBarrierKind::NoWriteBarrier,
                    offset,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
                OpIndex::invalid()
            }
        }
    }
}

impl
    WasmLoweringReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_any_convert_extern(
        this: *mut Self,
        object: V<Object>,
        is_shared: SharedFlag,
        is_nullable: bool,
    ) -> V<Object> {
        rt::object!(
            Label<LabelBase<false, Object>>,
            end_label = Label::<LabelBase<false, Object>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            null_label = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(
                Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            smi_label = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            int_to_smi_label = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(
                Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            heap_number_label = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(
                Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            custom_map_wrapper_label =
                Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerWasmLoweringReducerMachineOptimizationReducer,
                    GraphVisitor<
                        WasmLoweringReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        if is_nullable {
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
                LabelBase_2<false>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_null_assembler(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        object,
                        WASM_EXTERN_REF.base.to_value_type(),
                    ),
                    BranchHint::None,
                ),
                null_label,
                rt::zeroed!(tuple_0),
            );
        }
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                ),
                BranchHint::None,
            ),
            smi_label,
            rt::zeroed!(tuple_0),
        );
        // We don't need to mark the object as potentially-shared because we put
        // TSan annotations on the any->extern conversion.
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    instance_types::HEAP_NUMBER_TYPE,
                    SharedFlag::new(false),
                ),
                BranchHint::None,
            ),
            heap_number_label,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
                    SharedFlag::new(false),
                ),
                BranchHint::None,
            ),
            custom_map_wrapper_label,
            rt::zeroed!(tuple_0),
        );
        // For anything else, just pass through the value.
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, &TupleV::<V<Object>>::from_u(object)
        );
        if is_nullable {
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), null_label, SourceLocation::current_if_debug()
            )
            .parts();
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                LabelBase<false, Object>,
                *const TupleV<V<Object>>,
                TupleV<V<Object>>,
                TupleV<V<Object>>,
                (),
                List1ReducerBase,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                end_label,
                &TupleV::<V<Object>>::from_u_2::<V<HeapObject>, HeapObject>(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::null::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), WASM_ANY_REF.base.to_value_type()
                    ),
                ),
            );
        }
        // Canonicalize SMI.
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), smi_label, SourceLocation::current_if_debug())
        .parts();
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, &TupleV::<V<Object>>::from_u(object)
        );
        // Convert HeapNumber to SMI if possible.
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            heap_number_label,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let float_value = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_heap_number_value(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<HeapNumber>::cast::<Object>(object),
        );
        // Check range of float value.
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float64_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(float_value),
                    ConstOrV::<Float64, f64>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float64_constant_f64_2::<
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), INT31_MIN_VALUE as f64
                        ),
                    ),
                ),
                BranchHint::None,
            ),
            end_label,
            &TupleV::<V<Object>>::from_u(object),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float64_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float64_constant_f64_2::<
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), INT31_MAX_VALUE as f64
                        ),
                    ),
                    ConstOrV::<Float64, f64>::from_v(float_value),
                ),
                BranchHint::None,
            ),
            end_label,
            &TupleV::<V<Object>>::from_u(object),
        );
        // Check if value is -0.
        let float_bits = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::bitcast_float64_to_word64(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Float64, f64>::from_v(float_value),
        );
        let is_minus_zero = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word64_equal(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(float_bits),
            ConstOrV::<Word64, usize>::new(MINUS_ZERO_BITS as usize),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(is_minus_zero, BranchHint::None),
            end_label,
            &TupleV::<V<Object>>::from_u(object),
        );
        // Check if value is integral.
        let int_value = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::truncate_float64_to_int32_overflow_undefined_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(float_value));
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(float_value),
                    ConstOrV::<Float64, f64>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::change_int32_to_float64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(int_value),
                        ),
                    ),
                ),
                BranchHint::None,
            ),
            int_to_smi_label,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, &TupleV::<V<Object>>::from_u(object)
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), int_to_smi_label, SourceLocation::current_if_debug()
        )
        .parts();
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            end_label,
            &TupleV::<V<Object>>::from_u_2::<V<Smi>, Smi>(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::tag_smi::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(int_value),
                ),
            ),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            custom_map_wrapper_label,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let custom_map =
            V::<WasmCustomMap>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                object.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMapWrapper, wrapped) as i32,
            ));
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            end_label,
            &TupleV::<V<Object>>::from_u_2::<V<WasmCustomMap>, WasmCustomMap>(custom_map),
        );
        let result =
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                LabelBase<false, Object>,
                TupleBoolV<V<Object>>,
                List1ReducerBase,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_extern_convert_any(this: *mut Self, object: V<Object>, is_nullable: bool) -> V<Object> {
        rt::object!(
            Label<LabelBase<false, Object>>,
            end = Label::<LabelBase<false, Object>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        if is_nullable {
            {
                let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerMachineOptimizationReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_null_assembler(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object, WASM_ANY_REF.base.to_value_type()), BranchHint::None), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                            LabelBase<false, Object>,
                            *const TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            (),
                            List1ReducerBase,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            end,
                            &TupleV::<V<Object>>::from_u_2::<V<HeapObject>, HeapObject>(
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::null::<
                                    MachineOptimizationReducer<
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                        >,
                                    >,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    WASM_EXTERN_REF.base.to_value_type(),
                                ),
                            ),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
        // TODO(jkummerow): Would be nice if we had type information to decide
        // which checks are necessary.
        // Perhaps move this lowering to the WasmGCTypedOptimizationReducer?
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                ),
                BranchHint::None,
            ),
            end,
            &TupleV::<V<Object>>::from_u(object),
        );
        let maybe_shared = SharedFlag::new(V8_FLAGS.wasm_shared.to_bool());
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if_not::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    instance_types::WASM_CUSTOM_MAP_TYPE,
                    maybe_shared,
                ),
                BranchHint::None,
            ),
            end,
            &TupleV::<V<Object>>::from_u(object),
        );
        // For WasmCustomMaps, fetch or allocate their JS wrapper.
        let maybe_wrapper =
            V::<Object>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                object.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMap, js_wrapper) as i32,
            ));
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if_not::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_null_assembler(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    maybe_wrapper,
                    WASM_EXTERN_REF.base.to_value_type(),
                ),
                BranchHint::False,
            ),
            end,
            &TupleV::<V<Object>>::from_u(maybe_wrapper),
        );
        let wrapper: V<JSObject> = if matches!(
            PipelineData::pipeline_kind(AssemblerWasmLoweringReducerMachineOptimizationReducer::data(Self::asm(this))),
            TurboshaftPipelineKind::Wasm
        ) {
            V::<JSObject>::from_op_index(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::wasm_call_runtime::<
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerWasmLoweringReducerMachineOptimizationReducer::phase_zone(Self::asm(this)),
                    FunctionId::WasmExternConvertAny,
                    initializer_list::of(&[object.base]),
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::no_context_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ),
                    CanThrow::new(true),
                ),
            )
        } else {
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::call_runtime_wasm_extern_convert_any::<
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::no_context_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ),
                &WasmExternConvertAnyArguments { object },
            )
        };
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            end,
            &TupleV::<V<Object>>::from_u_2::<V<JSObject>, JSObject>(wrapper),
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
            LabelBase<false, Object>,
            TupleBoolV<V<Object>>,
            List1ReducerBase,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_array_set(
        this: *mut Self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        value: V<Any>,
        element_type: ValueType,
        is_shared: SharedFlag,
        mut memory_order: optional<u8>,
        write_barrier: WriteBarrierKind,
        kind: ArraySetOpKind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if eq_x_v(&raw const memory_order, &atomic_memory_order::ACQ_REL) {
            memory_order = optional::<u8>::from_v(atomic_memory_order::SEQ_CST);
        }
        let mut store_kind = LoadOpKind::tagged_base();
        if memory_order.base.base.base.base.base.has_value() {
            store_kind = store_kind.atomic();
        }
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::store_optional_op_index_atomic_memory_order::<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, (), AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), array.base, OptionalOpIndex::from_op_index(Self::array_index_to_int_ptr::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(this, index).base), value.base, store_kind, Self::representation_for(this, element_type, true), write_barrier, memory_order, WasmArray::header_size_with_is_shared(is_shared), element_type.base.value_kind_size_log2(), matches!(kind, ArraySetOpKind::Initialize), TRUSTED_POINTER_NULL_TAG);
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_array_atomic_rmw(
        this: *mut Self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOpBinOp,
        element_type: ValueType,
        is_shared: SharedFlag,
        memory_order: AtomicMemoryOrder,
    ) -> OpIndex {
        let repr = Self::representation_for(this, element_type, false);
        let index_scaled = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word_ptr_shift_left_3::<
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(Self::array_index_to_int_ptr::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                List1ReducerBase,
            >(this, index)),
            ConstOrV::<Word32, u32>::new(element_type.base.value_kind_size_log2() as u32),
        );
        let offset = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(index_scaled),
            ConstOrV::<Word64, usize>::new(
                WasmArray::header_size_with_is_shared(is_shared).wrapping_sub(HEAP_OBJECT_TAG) as usize,
            ),
        );
        if matches!(bin_op, AtomicRMWOpBinOp::CompareExchange) {
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::atomic_compare_exchange::<
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Any>::from_v::<Union<WasmArray, WasmNull>>(array),
                offset,
                expected.value(),
                value,
                repr.to_register_representation(),
                repr,
                MemoryAccessKind::Normal,
                RegisterRepresentation::tagged(),
            )
        } else {
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::atomic_rmw::<
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Any>::from_v::<Union<WasmArray, WasmNull>>(array),
                offset,
                value,
                bin_op,
                repr.to_register_representation(),
                repr,
                MemoryAccessKind::Normal,
                RegisterRepresentation::tagged(),
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_array(
        this: *mut Self,
        rtt: V<Map>,
        length: V<Word32>,
        array_type: *const ArrayType,
    ) -> V<WasmArray> {
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::trap_if_not(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::uint32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(length),
                    ConstOrV::<Word32, u32>::new(WasmArray::max_length(array_type) as u32),
                ),
            ),
            trap_id::TRAP_ARRAY_TOO_LARGE,
        );
        let element_type = (*array_type).element_type();
        let is_shared = (*array_type).base.is_shared();
        // round_up(length * value_size, OBJECT_ALIGNMENT) =
        //   RoundDown(length * value_size + OBJECT_ALIGNMENT - 1,
        //             OBJECT_ALIGNMENT);
        let padded_length = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_mul(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(length),
                            ConstOrV::<Word32, u32>::new(element_type.base.value_kind_size() as u32),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new((OBJECT_ALIGNMENT - 1) as u32),
                ),
            ),
            ConstOrV::<Word32, u32>::new(-OBJECT_ALIGNMENT as u32),
        );
        let mut a = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::allocate::<
            WasmArray,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::change_uint32_to_uint_ptr(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_add(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(padded_length),
                        ConstOrV::<Word32, u32>::new(WasmArray::header_size_with_is_shared(is_shared) as u32),
                    ),
                ),
            ),
            if *SharedFlag::to_bool(&raw const is_shared) { AllocationType::SharedOld } else { AllocationType::Young },
            if *SharedFlag::to_bool(&raw const is_shared) {
                AllocationAlignment::DoubleAligned
            } else {
                AllocationAlignment::TaggedAligned
            },
        );
        // TODO(14108): The map and empty fixed array initialization should be an
        // immutable store.
        // not used for stores
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::initialize_field_field_access::<WasmArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut a,
            &AccessBuilder::for_map(
                if *SharedFlag::to_bool(&raw const is_shared) {
                    WriteBarrierKind::MapWriteBarrier
                } else {
                    WriteBarrierKind::NoWriteBarrier
                },
                is_shared,
            ),
            V::<Any>::from_v::<Map>(rtt),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::initialize_field_field_access::<WasmArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash(),
            V::<Any>::from_v::<HeapObject>(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::root_constant_with_index::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), RootIndex::EmptyFixedArray),
            ),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::initialize_field_field_access::<WasmArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut a,
            &AccessBuilder::for_wasm_array_length(),
            V::<Any>::from_v::<Word32>(length),
        );
        // Note: Only the array header initialization is finished here, the elements
        // still need to be initialized by other code.
        let array = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::finish_initialization::<WasmArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut a,
        );
        array
    }

    #[inline]
    pub unsafe fn reduce_wasm_ref_func(
        this: *mut Self,
        wasm_instance: V<WasmTrustedInstanceData>,
        function_index: u32,
    ) -> V<WasmFuncRef> {
        let func_refs =
            V::<FixedArray>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                wasm_instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::FUNC_REFS_OFFSET as i32,
            ));
        let maybe_func_ref =
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_fixed_array_element(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                func_refs,
                function_index as i32,
            );
        rt::object!(
            Label<LabelBase<false, WasmFuncRef>>,
            done = Label::<LabelBase<false, WasmFuncRef>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerMachineOptimizationReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound =
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_smi(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    maybe_func_ref,
                                ),
                                BranchHint::False,
                            ),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    let from_builtin =
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::call_wasm_builtin::<
                            *const WasmRefFuncArguments,
                            WasmFuncRef,
                            WasmRefFunc,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &WasmRefFuncArguments {
                                wasm_instance,
                                function_index:
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant::<
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                        >,
                                        (),
                                        (),
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), function_index
                                    ),
                            },
                        );
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                        LabelBase<false, WasmFuncRef>,
                        *const TupleV<V<WasmFuncRef>>,
                        TupleV<V<WasmFuncRef>>,
                        TupleV<V<WasmFuncRef>>,
                        (),
                        List1ReducerBase,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<WasmFuncRef>>::from_u(from_builtin),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                        LabelBase<false, WasmFuncRef>,
                        *const TupleV<V<WasmFuncRef>>,
                        TupleV<V<WasmFuncRef>>,
                        TupleV<V<WasmFuncRef>>,
                        (),
                        List1ReducerBase,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<WasmFuncRef>>::from_u(V::<WasmFuncRef>::cast::<Object>(maybe_func_ref)),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let result_value =
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                LabelBase<false, WasmFuncRef>,
                TupleBoolV<V<WasmFuncRef>>,
                List1ReducerBase,
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        result_value
    }

    #[inline]
    pub unsafe fn reduce_string_as_wtf16(this: *mut Self, string: V<String>) -> V<String> {
        rt::object!(
            Label<LabelBase<false, String>>,
            done = Label::<LabelBase<false, String>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let instance_type = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_instance_type_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_map_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Object>::from_v::<String>(string),
                SharedFlag::new(false),
            ),
        );
        let string_representation =
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(instance_type),
                ConstOrV::<Word32, u32>::new(STRING_REPRESENTATION_MASK),
            );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
            LabelBase<false, String>,
            *const TupleV<V<String>>,
            TupleV<V<String>>,
            TupleV<V<String>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(string_representation),
                    ConstOrV::<Word32, u32>::new(kSeqStringTag),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<String>>::from_u(string),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
            LabelBase<false, String>,
            *const TupleV<V<String>>,
            TupleV<V<String>>,
            TupleV<V<String>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleV::<V<String>>::from_u(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::wasm_call_builtin_through_jumptable::<
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &TupleV::<V<String>>::from_u(string)
                ),
            ),
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
            LabelBase<false, String>,
            TupleBoolV<V<String>>,
            List1ReducerBase,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_string_prepare_for_get_code_unit(this: *mut Self, original_string: V<Object>) -> OpIndex {
        // string
        // instance type
        // offset
        rt::object!(
            LoopLabelObject,
            dispatch = LoopLabelObject::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >(Self::asm(this), SourceLocation::current_if_debug())
        );
        // string
        // instance type
        // offset
        rt::object!(
            Label<LabelBaseObject<false, Word32>>,
            direct_string = Label::<LabelBaseObject<false, Word32>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(
                Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
            )
        );
        // These values will be used to replace the original node's projections.
        // The first, "string", is either a SeqString or Tagged<Smi>(0) (in case of
        // external string). Notably this makes it GC-safe: if that string moves,
        // this pointer will be updated accordingly. The second, "offset", has full
        // register width so that it can be used to store external pointers: for
        // external strings, we add up the character backing store's base address
        // and any slice offset. The third, "character width", is a shift width,
        // i.e. it is 0 for one-byte strings, 1 for two-byte strings,
        // CHAR_WIDTH_BAILOUT_SENTINEL for uncached external strings (for which
        // "string"/"offset" are invalid and unusable).
        // string
        // offset
        // character width
        rt::object!(
            Label<LabelBaseObject<false, Word64>>,
            done = Label::<LabelBaseObject<false, Word64>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let original_type = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_instance_type_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_map_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                original_string,
                SharedFlag::new(false),
            ),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_loop_label_ref::<
            LabelBaseObject<true, Word32>,
            LabelBaseBlockDataObject<true, Word32>,
            OptionalObject,
            *const TupleObjectWord32ConstOrV,
            TupleObjectWord32V,
            TupleObjectWord32ConstOrV,
            List1ReducerBase,
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            dispatch,
            &TupleObjectWord32ConstOrV::with_3_u_word32(original_string, original_type, 0),
        );
        let (mut run_loop_672, string, instance_type, offset) =
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind_loop::<
                LabelBaseObject<true, Word32>,
                LabelBaseBlockDataObject<true, Word32>,
                OptionalObject,
                TupleBoolObjectWord32,
                List1ReducerBase,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), dispatch, SourceLocation::current_if_debug()
            )
            .parts();
        while run_loop_672 {
            {
                rt::object!(
                    Label<LabelBase_2<false>>,
                    thin_string = Label::<LabelBase_2<false>>::construct_assembler::<
                        AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        GraphVisitor<
                            WasmLoweringReducer<
                                MachineOptimizationReducer<
                                    EmitProjectionReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                    >(
                        Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                rt::object!(
                    Label<LabelBase_2<false>>,
                    cons_string = Label::<LabelBase_2<false>>::construct_assembler::<
                        AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        GraphVisitor<
                            WasmLoweringReducer<
                                MachineOptimizationReducer<
                                    EmitProjectionReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                    >(
                        Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
                    LabelBaseObject<false, Word32>,
                    *const TupleObjectWord32ConstOrV,
                    TupleObjectWord32V,
                    TupleObjectWord32ConstOrV,
                    List1ReducerBase,
                    List1ReducerBase,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(instance_type),
                                    ConstOrV::<Word32, u32>::new(IS_INDIRECT_STRING_MASK),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(IS_DIRECT_STRING_TAG as u32),
                        ),
                        BranchHint::None,
                    ),
                    direct_string,
                    &TupleObjectWord32ConstOrV::with_3_u_object(string, instance_type, offset),
                );
                // Handle indirect strings.
                let string_representation =
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(instance_type),
                        ConstOrV::<Word32, u32>::new(STRING_REPRESENTATION_MASK),
                    );
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
                    LabelBase_2<false>,
                    tuple_0,
                    tuple_0,
                    tuple_0,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(string_representation),
                            ConstOrV::<Word32, u32>::new(kThinStringTag),
                        ),
                        BranchHint::None,
                    ),
                    thin_string,
                    rt::zeroed!(tuple_0),
                );
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
                    LabelBase_2<false>,
                    tuple_0,
                    tuple_0,
                    tuple_0,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(string_representation),
                            ConstOrV::<Word32, u32>::new(kConsStringTag),
                        ),
                        BranchHint::None,
                    ),
                    cons_string,
                    rt::zeroed!(tuple_0),
                );
                // Sliced string.
                let new_offset = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(offset),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::untag_smi::<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_field::<
                                Smi,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                string,
                                &AccessBuilder::for_sliced_string_offset(),
                            ),
                        ),
                    ),
                );
                let parent = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    string,
                    &AccessBuilder::for_sliced_string_parent(),
                );
                let parent_type =
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            parent,
                            SharedFlag::new(false),
                        ),
                    );
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_loop_label_ref::<LabelBaseObject<true, Word32>, LabelBaseBlockDataObject<true, Word32>, OptionalObject, *const TupleObjectWord32ConstOrV, TupleObjectWord32V, TupleObjectWord32ConstOrV, List1ReducerBase, List1ReducerBase>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), dispatch, &TupleObjectWord32ConstOrV::with_3_u_object(parent, parent_type, new_offset));
                // Thin string.
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    thin_string,
                    SourceLocation::current_if_debug(),
                )
                .parts();
                let actual = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    string,
                    &AccessBuilder::for_thin_string_actual(),
                );
                let actual_type =
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            actual,
                            SharedFlag::new(false),
                        ),
                    );
                // ThinStrings always reference (internalized) direct strings.
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                    LabelBaseObject<false, Word32>,
                    *const TupleObjectWord32ConstOrV,
                    TupleObjectWord32V,
                    TupleObjectWord32ConstOrV,
                    List1ReducerBase,
                    List1ReducerBase,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    direct_string,
                    &TupleObjectWord32ConstOrV::with_3_u_object(actual, actual_type, offset),
                );
                // Flat cons string. (Non-flat cons strings are ruled out by
                // string.as_wtf16.)
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    cons_string,
                    SourceLocation::current_if_debug(),
                )
                .parts();
                let first = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    string,
                    &AccessBuilder::for_cons_string_first(),
                );
                let first_type =
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            first,
                            SharedFlag::new(false),
                        ),
                    );
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_loop_label_ref::<LabelBaseObject<true, Word32>, LabelBaseBlockDataObject<true, Word32>, OptionalObject, *const TupleObjectWord32ConstOrV, TupleObjectWord32V, TupleObjectWord32ConstOrV, List1ReducerBase, List1ReducerBase>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), dispatch, &TupleObjectWord32ConstOrV::with_3_u_object(first, first_type, offset));
            }
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_end_loop::<
                LabelBaseObject<true, Word32>,
                LabelBaseBlockDataObject<true, Word32>,
                OptionalObject,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), dispatch);
            run_loop_672 = false;
        }
        {
            let (_, string, instance_type, offset) =
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                    LabelBaseObject<false, Word32>,
                    TupleBoolObjectWord32,
                    List1ReducerBase,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    direct_string,
                    SourceLocation::current_if_debug(),
                )
                .parts();
            let is_onebyte = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(instance_type),
                ConstOrV::<Word32, u32>::new(STRING_ENCODING_MASK),
            );
            // Char width shift is 1 - (is_onebyte).
            let charwidth_shift = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_sub(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::new(1),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_shift_right_logical::<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(is_onebyte),
                        ConstOrV::<Word32, u32>::new(3),
                    ),
                ),
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                external = Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerWasmLoweringReducerMachineOptimizationReducer,
                    GraphVisitor<
                        WasmLoweringReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                >(
                    Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                )
            );
            let string_representation =
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::<Word32, u32>::new(STRING_REPRESENTATION_MASK),
                );
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
                LabelBase_2<false>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(string_representation),
                        ConstOrV::<Word32, u32>::new(kExternalStringTag),
                    ),
                    BranchHint::None,
                ),
                external,
                rt::zeroed!(tuple_0),
            );
            // Sequential string.
            let chars_start_offset = AccessBuilder::for_seq_one_byte_string_character().header_size;
            let final_offset = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::new(chars_start_offset.wrapping_sub(HEAP_OBJECT_TAG) as u32),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_shift_left_3::<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(offset),
                        ConstOrV::<Word32, u32>::from_v(charwidth_shift),
                    ),
                ),
            );
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                LabelBaseObject<false, Word64>,
                *const TupleObjectWord64ConstOrV,
                TupleObjectWord64V,
                TupleObjectWord64ConstOrV,
                List1ReducerBase,
                List1ReducerBase,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &{
                let a = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::change_int32_to_int_ptr(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(final_offset),
                );
                TupleObjectWord64ConstOrV::with_3_u_object(string, a, charwidth_shift)
            });
            // External string.
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), external, SourceLocation::current_if_debug()
            )
            .parts();
            // offset
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
                LabelBaseObject<false, Word64>,
                *const TupleObjectWord64ConstOrV,
                TupleObjectWord64V,
                TupleObjectWord64ConstOrV,
                List1ReducerBase,
                List1ReducerBase,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(instance_type),
                        ConstOrV::<Word32, u32>::new(UNCACHED_EXTERNAL_STRING_MASK),
                    ),
                    BranchHint::None,
                ),
                done,
                &TupleObjectWord64ConstOrV::with_3_u_word64_object(string, 0, CHAR_WIDTH_BAILOUT_SENTINEL),
            );
            let field_access = AccessBuilder::for_external_string_resource_data();
            let resource =
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_external_pointer_from_object::<
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    string,
                    field_access.offset,
                    field_access.external_pointer_tag,
                );
            let shifted_offset = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_shift_left_3::<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(offset),
                ConstOrV::<Word32, u32>::from_v(charwidth_shift),
            );
            let final_offset_external = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(resource),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::change_int32_to_int_ptr(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(shifted_offset),
                    ),
                ),
            );
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                LabelBaseObject<false, Word64>,
                *const TupleObjectWord64ConstOrV,
                TupleObjectWord64V,
                TupleObjectWord64ConstOrV,
                List1ReducerBase,
                List1ReducerBase,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                &TupleObjectWord64ConstOrV::with_3_u_word64_smi(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::smi_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Smi::from_int(0),
                    ),
                    final_offset_external,
                    charwidth_shift,
                ),
            );
        }
        let (_, base, final_offset, charwidth_shift) =
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                LabelBaseObject<false, Word64>,
                TupleBoolObjectWord64,
                List1ReducerBase,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
            )
            .parts();
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::make_tuple_initializer_list::<
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            initializer_list::of(&[
                V::<Any>::from_v::<Object>(base),
                V::<Any>::from_v::<Word64>(final_offset),
                V::<Any>::from_v::<Word32>(charwidth_shift),
            ]),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        rt::object!(
            Label<LabelBase_2<false>>,
            end_label = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // TODO(jkummerow): Consider using a trapping map load instead of the null
        // check, and adjusting its message to be "illegal cast" instead of "null
        // deref".
        Self::emit_wasm_type_check_rtt(
            this,
            object,
            rtt.value(),
            config,
            V8_FLAGS.wasm_skip_null_checks.to_bool(),
            move |condition: ConditionWithHint,
                  early_exit: EarlyExitConfig<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >| {
                if early_exit.result_value {
                    if early_exit.negated {
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if_not::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), condition, end_label, rt::zeroed!(tuple_0));
                    } else {
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
                            LabelBase_2<false>,
                            tuple_0,
                            tuple_0,
                            tuple_0,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            condition,
                            end_label,
                            rt::zeroed!(tuple_0),
                        );
                    }
                } else if early_exit.negated {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::trap_if_not_eager_frame_state(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(condition.condition()),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                } else {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::trap_if_eager_frame_state(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(condition.condition()),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                }
            },
            move |condition: V<Word32>| {
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(condition),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                    LabelBase_2<false>,
                    tuple_0,
                    tuple_0,
                    tuple_0,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, rt::zeroed!(tuple_0)
                );
            },
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, SourceLocation::current_if_debug())
        .parts();
        object
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<Word32> {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            end_label = Label::<LabelBase<false, Word32>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        Self::emit_wasm_type_check_rtt(
            this,
            object,
            rtt.value(),
            config,
            false,
            move |condition: ConditionWithHint,
                  early_exit: EarlyExitConfig<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >| {
                if early_exit.negated {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if_not::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        List1ReducerBase,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        condition,
                        end_label,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_bool(early_exit.result_value),
                    );
                } else {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        List1ReducerBase,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        condition,
                        end_label,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_bool(early_exit.result_value),
                    );
                }
            },
            move |condition: V<Word32>| {
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1ReducerBase,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    end_label,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(condition),
                );
            },
        );
        let result =
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                LabelBase<false, Word32>,
                TupleBoolV<V<Word32>>,
                List1ReducerBase,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        result
    }
}

impl WasmLoweringReducer<StringEscapeAnalysisReducer> {
    #[inline]
    pub unsafe fn reduce_any_convert_extern(
        this: *mut Self,
        object: V<Object>,
        is_shared: SharedFlag,
        is_nullable: bool,
    ) -> V<Object> {
        rt::object!(
            Label<LabelBase<false, Object>>,
            end_label = Label::<LabelBase<false, Object>>::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            null_label =
                Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            smi_label = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            int_to_smi_label =
                Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            heap_number_label =
                Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            custom_map_wrapper_label =
                Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        if is_nullable {
            goto_if_4!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_null(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        object,
                        WASM_EXTERN_REF.base.to_value_type()
                    ),
                    BranchHint::None
                ),
                null_label
            );
        }
        goto_if_4!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object
                ),
                BranchHint::None
            ),
            smi_label
        );
        // We don't need to mark the object as potentially-shared because we put
        // TSan annotations on the any->extern conversion.
        goto_if_4!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    instance_types::HEAP_NUMBER_TYPE,
                    SharedFlag::new(false)
                ),
                BranchHint::None
            ),
            heap_number_label
        );
        goto_if_4!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
                    SharedFlag::new(false)
                ),
                BranchHint::None
            ),
            custom_map_wrapper_label
        );
        // For anything else, just pass through the value.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, &TupleV::<V<Object>>::from_u(object)
        );
        if is_nullable {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), null_label, SourceLocation::current_if_debug()
            )
            .parts();
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                LabelBase<false, Object>,
                *const TupleV<V<Object>>,
                TupleV<V<Object>>,
                TupleV<V<Object>>,
                (),
                List1MachineLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                end_label,
                &TupleV::<V<Object>>::from_u_2::<V<HeapObject>, HeapObject>(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::null::<
                        StringEscapeAnalysisReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), WASM_ANY_REF.base.to_value_type()
                    ),
                ),
            );
        }
        // Canonicalize SMI.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), smi_label, SourceLocation::current_if_debug())
        .parts();
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, &TupleV::<V<Object>>::from_u(object)
        );
        // Convert HeapNumber to SMI if possible.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            heap_number_label,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let float_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<HeapNumber>::cast::<Object>(object),
        );
        // Check range of float value.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(float_value),
                    ConstOrV::<Float64, f64>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant_f64_2::<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                >,
                            >,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), INT31_MIN_VALUE as f64
                        ),
                    ),
                ),
                BranchHint::None,
            ),
            end_label,
            &TupleV::<V<Object>>::from_u(object),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant_f64_2::<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                >,
                            >,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), INT31_MAX_VALUE as f64
                        ),
                    ),
                    ConstOrV::<Float64, f64>::from_v(float_value),
                ),
                BranchHint::None,
            ),
            end_label,
            &TupleV::<V<Object>>::from_u(object),
        );
        // Check if value is -0.
        let float_bits = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_float64_to_word64(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Float64, f64>::from_v(float_value),
        );
        let is_minus_zero = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(float_bits),
            ConstOrV::<Word64, usize>::new(MINUS_ZERO_BITS as usize),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(is_minus_zero, BranchHint::None),
            end_label,
            &TupleV::<V<Object>>::from_u(object),
        );
        // Check if value is integral.
        let int_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_int32_overflow_undefined_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(float_value));
        goto_if_4!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(float_value),
                    ConstOrV::<Float64, f64>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(int_value)
                        )
                    )
                ),
                BranchHint::None
            ),
            int_to_smi_label
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, &TupleV::<V<Object>>::from_u(object)
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), int_to_smi_label, SourceLocation::current_if_debug()
        )
        .parts();
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            end_label,
            &TupleV::<V<Object>>::from_u_2::<V<Smi>, Smi>(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(int_value),
                ),
            ),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            custom_map_wrapper_label,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let custom_map = V::<WasmCustomMap>::from_op_index(
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                object.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMapWrapper, wrapped) as i32,
            ),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            end_label,
            &TupleV::<V<Object>>::from_u_2::<V<WasmCustomMap>, WasmCustomMap>(custom_map),
        );
        let result =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                LabelBase<false, Object>,
                TupleBoolV<V<Object>>,
                List1MachineLoweringReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_extern_convert_any(this: *mut Self, object: V<Object>, is_nullable: bool) -> V<Object> {
        rt::object!(
            Label<LabelBase<false, Object>>,
            end = Label::<LabelBase<false, Object>>::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        if is_nullable {
            {
                let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_null(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object, WASM_ANY_REF.base.to_value_type()), BranchHint::None), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                            LabelBase<false, Object>,
                            *const TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            (),
                            List1MachineLoweringReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            end,
                            &TupleV::<V<Object>>::from_u_2::<V<HeapObject>, HeapObject>(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::null::<
                                    StringEscapeAnalysisReducer,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    WASM_EXTERN_REF.base.to_value_type(),
                                ),
                            ),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
        // TODO(jkummerow): Would be nice if we had type information to decide
        // which checks are necessary.
        // Perhaps move this lowering to the WasmGCTypedOptimizationReducer?
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                ),
                BranchHint::None,
            ),
            end,
            &TupleV::<V<Object>>::from_u(object),
        );
        let maybe_shared = SharedFlag::new(V8_FLAGS.wasm_shared.to_bool());
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    instance_types::WASM_CUSTOM_MAP_TYPE,
                    maybe_shared,
                ),
                BranchHint::None,
            ),
            end,
            &TupleV::<V<Object>>::from_u(object),
        );
        // For WasmCustomMaps, fetch or allocate their JS wrapper.
        let maybe_wrapper =
            V::<Object>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                object.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMap, js_wrapper) as i32,
            ));
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_null(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    maybe_wrapper,
                    WASM_EXTERN_REF.base.to_value_type(),
                ),
                BranchHint::False,
            ),
            end,
            &TupleV::<V<Object>>::from_u(maybe_wrapper),
        );
        let wrapper: V<JSObject> = if matches!(
            PipelineData::pipeline_kind(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::data(Self::asm(this))),
            TurboshaftPipelineKind::Wasm
        ) {
            V::<JSObject>::from_op_index(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::wasm_call_runtime::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    ReducerBase<
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::phase_zone(Self::asm(this)),
                    FunctionId::WasmExternConvertAny,
                    initializer_list::of(&[object.base]),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::no_context_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ),
                    CanThrow::new(true),
                ),
            )
        } else {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_runtime_wasm_extern_convert_any::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::no_context_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ),
                &WasmExternConvertAnyArguments { object },
            )
        };
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            end,
            &TupleV::<V<Object>>::from_u_2::<V<JSObject>, JSObject>(wrapper),
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, Object>,
            TupleBoolV<V<Object>>,
            List1MachineLoweringReducer,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_array_set(
        this: *mut Self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        value: V<Any>,
        element_type: ValueType,
        is_shared: SharedFlag,
        mut memory_order: optional<u8>,
        write_barrier: WriteBarrierKind,
        kind: ArraySetOpKind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if eq_x_v(&raw const memory_order, &atomic_memory_order::ACQ_REL) {
            memory_order = optional::<u8>::from_v(atomic_memory_order::SEQ_CST);
        }
        let mut store_kind = LoadOpKind::tagged_base();
        if memory_order.base.base.base.base.base.has_value() {
            store_kind = store_kind.atomic();
        }
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_optional_op_index_atomic_memory_order::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            (),
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            array.base,
            OptionalOpIndex::from_op_index(
                Self::array_index_to_int_ptr::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    List1MachineLoweringReducer,
                >(this, index)
                .base,
            ),
            value.base,
            store_kind,
            Self::representation_for(this, element_type, true),
            write_barrier,
            memory_order,
            WasmArray::header_size_with_is_shared(is_shared),
            element_type.base.value_kind_size_log2(),
            matches!(kind, ArraySetOpKind::Initialize),
            TRUSTED_POINTER_NULL_TAG,
        );
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_array_atomic_rmw(
        this: *mut Self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOpBinOp,
        element_type: ValueType,
        is_shared: SharedFlag,
        memory_order: AtomicMemoryOrder,
    ) -> OpIndex {
        let repr = Self::representation_for(this, element_type, false);
        let index_scaled = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_left_3::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(Self::array_index_to_int_ptr::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
            >(this, index)),
            ConstOrV::<Word32, u32>::new(element_type.base.value_kind_size_log2() as u32),
        );
        let offset = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(index_scaled),
            ConstOrV::<Word64, usize>::new(
                WasmArray::header_size_with_is_shared(is_shared).wrapping_sub(HEAP_OBJECT_TAG) as usize,
            ),
        );
        if matches!(bin_op, AtomicRMWOpBinOp::CompareExchange) {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::atomic_compare_exchange::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                ReducerBase<
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Any>::from_v::<Union<WasmArray, WasmNull>>(array),
                offset,
                expected.value(),
                value,
                repr.to_register_representation(),
                repr,
                MemoryAccessKind::Normal,
                RegisterRepresentation::tagged(),
            )
        } else {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::atomic_rmw::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                ReducerBase<
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Any>::from_v::<Union<WasmArray, WasmNull>>(array),
                offset,
                value,
                bin_op,
                repr.to_register_representation(),
                repr,
                MemoryAccessKind::Normal,
                RegisterRepresentation::tagged(),
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_array(
        this: *mut Self,
        rtt: V<Map>,
        length: V<Word32>,
        array_type: *const ArrayType,
    ) -> V<WasmArray> {
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::trap_if_not(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(length),
                    ConstOrV::<Word32, u32>::new(WasmArray::max_length(array_type) as u32),
                ),
            ),
            trap_id::TRAP_ARRAY_TOO_LARGE,
        );
        let element_type = (*array_type).element_type();
        let is_shared = (*array_type).base.is_shared();
        // round_up(length * value_size, OBJECT_ALIGNMENT) =
        //   RoundDown(length * value_size + OBJECT_ALIGNMENT - 1,
        //             OBJECT_ALIGNMENT);
        let padded_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_mul(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(length),
                            ConstOrV::<Word32, u32>::new(element_type.base.value_kind_size() as u32),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new((OBJECT_ALIGNMENT - 1) as u32),
                ),
            ),
            ConstOrV::<Word32, u32>::new(-OBJECT_ALIGNMENT as u32),
        );
        let mut a = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::allocate::<
            WasmArray,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_uint_ptr(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(padded_length),
                        ConstOrV::<Word32, u32>::new(WasmArray::header_size_with_is_shared(is_shared) as u32),
                    ),
                ),
            ),
            if *SharedFlag::to_bool(&raw const is_shared) { AllocationType::SharedOld } else { AllocationType::Young },
            if *SharedFlag::to_bool(&raw const is_shared) {
                AllocationAlignment::DoubleAligned
            } else {
                AllocationAlignment::TaggedAligned
            },
        );
        // TODO(14108): The map and empty fixed array initialization should be an
        // immutable store.
        // not used for stores
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access::<WasmArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut a,
            &AccessBuilder::for_map(
                if *SharedFlag::to_bool(&raw const is_shared) {
                    WriteBarrierKind::MapWriteBarrier
                } else {
                    WriteBarrierKind::NoWriteBarrier
                },
                is_shared,
            ),
            V::<Any>::from_v::<Map>(rtt),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access::<WasmArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash(),
            V::<Any>::from_v::<HeapObject>(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::root_constant_with_index::<
                    StringEscapeAnalysisReducer,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), RootIndex::EmptyFixedArray),
            ),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access::<WasmArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut a,
            &AccessBuilder::for_wasm_array_length(),
            V::<Any>::from_v::<Word32>(length),
        );
        // Note: Only the array header initialization is finished here, the elements
        // still need to be initialized by other code.
        let array = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::finish_initialization::<
            WasmArray,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut a);
        array
    }

    #[inline]
    pub unsafe fn reduce_wasm_ref_func(
        this: *mut Self,
        wasm_instance: V<WasmTrustedInstanceData>,
        function_index: u32,
    ) -> V<WasmFuncRef> {
        let func_refs =
            V::<FixedArray>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                wasm_instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::FUNC_REFS_OFFSET as i32,
            ));
        let maybe_func_ref =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_fixed_array_element(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                func_refs,
                function_index as i32,
            );
        rt::object!(
            Label<LabelBase<false, WasmFuncRef>>,
            done = Label::<LabelBase<false, WasmFuncRef>>::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    maybe_func_ref,
                                ),
                                BranchHint::False,
                            ),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    let from_builtin =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_wasm_builtin::<
                            *const WasmRefFuncArguments,
                            WasmFuncRef,
                            WasmRefFunc,
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &WasmRefFuncArguments {
                                wasm_instance,
                                function_index:
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant::<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >,
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                            >,
                                        >,
                                        GraphEmitter<
                                            StackBottom<
                                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                                List1MachineLoweringReducer,
                                            >,
                                        >,
                                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), function_index
                                    ),
                            },
                        );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                        LabelBase<false, WasmFuncRef>,
                        *const TupleV<V<WasmFuncRef>>,
                        TupleV<V<WasmFuncRef>>,
                        TupleV<V<WasmFuncRef>>,
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<WasmFuncRef>>::from_u(from_builtin),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                        LabelBase<false, WasmFuncRef>,
                        *const TupleV<V<WasmFuncRef>>,
                        TupleV<V<WasmFuncRef>>,
                        TupleV<V<WasmFuncRef>>,
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<WasmFuncRef>>::from_u(V::<WasmFuncRef>::cast::<Object>(maybe_func_ref)),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let result_value =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                LabelBase<false, WasmFuncRef>,
                TupleBoolV<V<WasmFuncRef>>,
                List1MachineLoweringReducer,
                StringEscapeAnalysisReducer,
                StringEscapeAnalysisReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        result_value
    }

    #[inline]
    pub unsafe fn reduce_string_as_wtf16(this: *mut Self, string: V<String>) -> V<String> {
        rt::object!(
            Label<LabelBase<false, String>>,
            done = Label::<LabelBase<false, String>>::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let instance_type =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<String>(string),
                    SharedFlag::new(false),
                ),
            );
        let string_representation =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(instance_type),
                ConstOrV::<Word32, u32>::new(STRING_REPRESENTATION_MASK),
            );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, String>,
            *const TupleV<V<String>>,
            TupleV<V<String>>,
            TupleV<V<String>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(string_representation),
                    ConstOrV::<Word32, u32>::new(kSeqStringTag),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<String>>::from_u(string),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, String>,
            *const TupleV<V<String>>,
            TupleV<V<String>>,
            TupleV<V<String>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleV::<V<String>>::from_u(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::wasm_call_builtin_through_jumptable::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &TupleV::<V<String>>::from_u(string)
                ),
            ),
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, String>,
            TupleBoolV<V<String>>,
            List1MachineLoweringReducer,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_string_prepare_for_get_code_unit(this: *mut Self, original_string: V<Object>) -> OpIndex {
        // string
        // instance type
        // offset
        rt::object!(
            LoopLabelObject,
            dispatch = LoopLabelObject::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                StringEscapeAnalysisReducer,
            >(Self::asm(this), SourceLocation::current_if_debug())
        );
        // string
        // instance type
        // offset
        rt::object!(
            Label<LabelBaseObject<false, Word32>>,
            direct_string =
                Label::<LabelBaseObject<false, Word32>>::construct_assembler::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // These values will be used to replace the original node's projections.
        // The first, "string", is either a SeqString or Tagged<Smi>(0) (in case of
        // external string). Notably this makes it GC-safe: if that string moves,
        // this pointer will be updated accordingly. The second, "offset", has full
        // register width so that it can be used to store external pointers: for
        // external strings, we add up the character backing store's base address
        // and any slice offset. The third, "character width", is a shift width,
        // i.e. it is 0 for one-byte strings, 1 for two-byte strings,
        // CHAR_WIDTH_BAILOUT_SENTINEL for uncached external strings (for which
        // "string"/"offset" are invalid and unusable).
        // string
        // offset
        // character width
        rt::object!(
            Label<LabelBaseObject<false, Word64>>,
            done = Label::<LabelBaseObject<false, Word64>>::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let original_type =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    original_string,
                    SharedFlag::new(false),
                ),
            );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<
            LabelBaseObject<true, Word32>,
            LabelBaseBlockDataObject<true, Word32>,
            OptionalObject,
            *const TupleObjectWord32ConstOrV,
            TupleObjectWord32V,
            TupleObjectWord32ConstOrV,
            List1MachineLoweringReducer,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            dispatch,
            &TupleObjectWord32ConstOrV::with_3_u_word32(original_string, original_type, 0),
        );
        let (mut run_loop_672, string, instance_type, offset) =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_loop::<
                LabelBaseObject<true, Word32>,
                LabelBaseBlockDataObject<true, Word32>,
                OptionalObject,
                TupleBoolObjectWord32,
                List1MachineLoweringReducer,
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                ReducerBase<
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), dispatch, SourceLocation::current_if_debug()
            )
            .parts();
        while run_loop_672 {
            {
                rt::object!(
                    Label<LabelBase_2<false>>,
                    thin_string = Label::<LabelBase_2<false>>::construct_assembler::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                    >(
                        Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                rt::object!(
                    Label<LabelBase_2<false>>,
                    cons_string = Label::<LabelBase_2<false>>::construct_assembler::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                    >(
                        Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                    LabelBaseObject<false, Word32>,
                    *const TupleObjectWord32ConstOrV,
                    TupleObjectWord32V,
                    TupleObjectWord32ConstOrV,
                    List1MachineLoweringReducer,
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(instance_type),
                                    ConstOrV::<Word32, u32>::new(IS_INDIRECT_STRING_MASK),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(IS_DIRECT_STRING_TAG as u32),
                        ),
                        BranchHint::None,
                    ),
                    direct_string,
                    &TupleObjectWord32ConstOrV::with_3_u_object(string, instance_type, offset),
                );
                // Handle indirect strings.
                let string_representation =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(instance_type),
                        ConstOrV::<Word32, u32>::new(STRING_REPRESENTATION_MASK),
                    );
                goto_if_4!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(string_representation),
                            ConstOrV::<Word32, u32>::new(kThinStringTag)
                        ),
                        BranchHint::None
                    ),
                    thin_string
                );
                goto_if_4!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(string_representation),
                            ConstOrV::<Word32, u32>::new(kConsStringTag)
                        ),
                        BranchHint::None
                    ),
                    cons_string
                );
                // Sliced string.
                let new_offset = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(offset),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                >,
                            >,
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                            ReducerBase<
                                GraphEmitter<
                                    StackBottom<
                                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                        List1MachineLoweringReducer,
                                    >,
                                >,
                            >,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                                Smi,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                string,
                                &AccessBuilder::for_sliced_string_offset(),
                            ),
                        ),
                    ),
                );
                let parent = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    string,
                    &AccessBuilder::for_sliced_string_parent(),
                );
                let parent_type =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            parent,
                            SharedFlag::new(false),
                        ),
                    );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<LabelBaseObject<true, Word32>, LabelBaseBlockDataObject<true, Word32>, OptionalObject, *const TupleObjectWord32ConstOrV, TupleObjectWord32V, TupleObjectWord32ConstOrV, List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), dispatch, &TupleObjectWord32ConstOrV::with_3_u_object(parent, parent_type, new_offset));
                // Thin string.
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    thin_string,
                    SourceLocation::current_if_debug(),
                )
                .parts();
                let actual = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    string,
                    &AccessBuilder::for_thin_string_actual(),
                );
                let actual_type =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            actual,
                            SharedFlag::new(false),
                        ),
                    );
                // ThinStrings always reference (internalized) direct strings.
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                    LabelBaseObject<false, Word32>,
                    *const TupleObjectWord32ConstOrV,
                    TupleObjectWord32V,
                    TupleObjectWord32ConstOrV,
                    List1MachineLoweringReducer,
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    direct_string,
                    &TupleObjectWord32ConstOrV::with_3_u_object(actual, actual_type, offset),
                );
                // Flat cons string. (Non-flat cons strings are ruled out by
                // string.as_wtf16.)
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    cons_string,
                    SourceLocation::current_if_debug(),
                )
                .parts();
                let first = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    string,
                    &AccessBuilder::for_cons_string_first(),
                );
                let first_type =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            first,
                            SharedFlag::new(false),
                        ),
                    );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<LabelBaseObject<true, Word32>, LabelBaseBlockDataObject<true, Word32>, OptionalObject, *const TupleObjectWord32ConstOrV, TupleObjectWord32V, TupleObjectWord32ConstOrV, List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), dispatch, &TupleObjectWord32ConstOrV::with_3_u_object(first, first_type, offset));
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_loop::<
                LabelBaseObject<true, Word32>,
                LabelBaseBlockDataObject<true, Word32>,
                OptionalObject,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), dispatch);
            run_loop_672 = false;
        }
        {
            let (_, string, instance_type, offset) =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                    LabelBaseObject<false, Word32>,
                    TupleBoolObjectWord32,
                    List1MachineLoweringReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    direct_string,
                    SourceLocation::current_if_debug(),
                )
                .parts();
            let is_onebyte = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(instance_type),
                ConstOrV::<Word32, u32>::new(STRING_ENCODING_MASK),
            );
            // Char width shift is 1 - (is_onebyte).
            let charwidth_shift = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::new(1),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_shift_right_logical::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                        ReducerBase<
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                        >,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(is_onebyte),
                        ConstOrV::<Word32, u32>::new(3),
                    ),
                ),
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                external = Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                >(
                    Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                )
            );
            let string_representation =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::<Word32, u32>::new(STRING_REPRESENTATION_MASK),
                );
            goto_if_4!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(string_representation),
                        ConstOrV::<Word32, u32>::new(kExternalStringTag)
                    ),
                    BranchHint::None
                ),
                external
            );
            // Sequential string.
            let chars_start_offset = AccessBuilder::for_seq_one_byte_string_character().header_size;
            let final_offset = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::new(chars_start_offset.wrapping_sub(HEAP_OBJECT_TAG) as u32),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_shift_left_3::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                        ReducerBase<
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                        >,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(offset),
                        ConstOrV::<Word32, u32>::from_v(charwidth_shift),
                    ),
                ),
            );
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                LabelBaseObject<false, Word64>,
                *const TupleObjectWord64ConstOrV,
                TupleObjectWord64V,
                TupleObjectWord64ConstOrV,
                List1MachineLoweringReducer,
                List1MachineLoweringReducer,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &{
                let a = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(final_offset),
                );
                TupleObjectWord64ConstOrV::with_3_u_object(string, a, charwidth_shift)
            });
            // External string.
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), external, SourceLocation::current_if_debug()
            )
            .parts();
            // offset
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                LabelBaseObject<false, Word64>,
                *const TupleObjectWord64ConstOrV,
                TupleObjectWord64V,
                TupleObjectWord64ConstOrV,
                List1MachineLoweringReducer,
                List1MachineLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(instance_type),
                        ConstOrV::<Word32, u32>::new(UNCACHED_EXTERNAL_STRING_MASK),
                    ),
                    BranchHint::None,
                ),
                done,
                &TupleObjectWord64ConstOrV::with_3_u_word64_object(string, 0, CHAR_WIDTH_BAILOUT_SENTINEL),
            );
            let field_access = AccessBuilder::for_external_string_resource_data();
            let resource =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_external_pointer_from_object::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    ReducerBase<
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    string,
                    field_access.offset,
                    field_access.external_pointer_tag,
                );
            let shifted_offset =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_shift_left_3::<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    ReducerBase<
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(offset),
                    ConstOrV::<Word32, u32>::from_v(charwidth_shift),
                );
            let final_offset_external =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(resource),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(shifted_offset),
                        ),
                    ),
                );
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                LabelBaseObject<false, Word64>,
                *const TupleObjectWord64ConstOrV,
                TupleObjectWord64V,
                TupleObjectWord64ConstOrV,
                List1MachineLoweringReducer,
                List1MachineLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                &TupleObjectWord64ConstOrV::with_3_u_word64_smi(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::smi_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Smi::from_int(0),
                    ),
                    final_offset_external,
                    charwidth_shift,
                ),
            );
        }
        let (_, base, final_offset, charwidth_shift) =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                LabelBaseObject<false, Word64>,
                TupleBoolObjectWord64,
                List1MachineLoweringReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
            )
            .parts();
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::make_tuple_initializer_list::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            initializer_list::of(&[
                V::<Any>::from_v::<Object>(base),
                V::<Any>::from_v::<Word64>(final_offset),
                V::<Any>::from_v::<Word32>(charwidth_shift),
            ]),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        rt::object!(
            Label<LabelBase_2<false>>,
            end_label = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // TODO(jkummerow): Consider using a trapping map load instead of the null
        // check, and adjusting its message to be "illegal cast" instead of "null
        // deref".
        Self::emit_wasm_type_check_rtt(
            this,
            object,
            rtt.value(),
            config,
            V8_FLAGS.wasm_skip_null_checks.to_bool(),
            move |condition: ConditionWithHint, early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>| {
                if early_exit.result_value {
                    if early_exit.negated {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), condition, end_label, rt::zeroed!(tuple_0));
                    } else {
                        goto_if_4!(this, condition, end_label);
                    }
                } else if early_exit.negated {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::trap_if_not_eager_frame_state(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(condition.condition()),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                } else {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::trap_if_eager_frame_state(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(condition.condition()),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                }
            },
            move |condition: V<Word32>| {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(condition),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                    LabelBase_2<false>,
                    tuple_0,
                    tuple_0,
                    tuple_0,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, rt::zeroed!(tuple_0)
                );
            },
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, SourceLocation::current_if_debug())
        .parts();
        object
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<Word32> {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            end_label = Label::<LabelBase<false, Word32>>::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        Self::emit_wasm_type_check_rtt(
            this,
            object,
            rtt.value(),
            config,
            false,
            move |condition: ConditionWithHint, early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>| {
                if early_exit.negated {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        condition,
                        end_label,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_bool(early_exit.result_value),
                    );
                } else {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        condition,
                        end_label,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_bool(early_exit.result_value),
                    );
                }
            },
            move |condition: V<Word32>| {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    end_label,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(condition),
                );
            },
        );
        let result =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                LabelBase<false, Word32>,
                TupleBoolV<V<Word32>>,
                List1MachineLoweringReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        result
    }
}
